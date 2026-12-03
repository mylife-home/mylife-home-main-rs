use std::{
    str::FromStr,
    sync::{Arc, Mutex},
    time::Duration,
};

use chrono::{DateTime, Local};
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use croner::{Cron, errors::CronError};
use thiserror::Error;
use tokio::task::JoinHandle;

#[derive(Debug, Error)]
#[error("'{pattern}' is not a cron schedule: {source}")]
pub struct BadSchedule {
    pattern: String,
    #[source]
    source: CronError,
}

#[derive(MylifePlugin, Debug)]
#[mylife_plugin(usage = "logic")]
pub struct Scheduler {
    #[mylife_config(
        description = "Definition cron du scheduler - https://crontab.guru/ - https://en.wikipedia.org/wiki/Cron"
    )]
    cron: String,

    #[mylife_state]
    enabled: State<bool>,

    #[mylife_state(description = "Sortie du sheduler")]
    trigger: State<bool>,

    #[mylife_state(description = "Description du planning dans un format lisible pour un humain")]
    schedule: State<String>,

    #[mylife_state(description = "Timestamp JS avant le prochain déclenchement")]
    next_date: State<f64>,

    waker: WakeHandle,
    pending: Pending,
    job: Option<JoinHandle<()>>,
}

impl MylifePluginHooks for Scheduler {
    type Error = BadSchedule;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            cron: String::new(),
            enabled: Default::default(),
            trigger: Default::default(),
            schedule: Default::default(),
            next_date: Default::default(),
            waker,
            pending: Default::default(),
            job: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let cron = Cron::from_str(&self.cron).map_err(|source| BadSchedule {
            pattern: self.cron.clone(),
            source,
        })?;

        let now = Local::now();

        let next = cron
            .find_next_occurrence(&now, false)
            .map_err(|source| BadSchedule {
                pattern: self.cron.clone(),
                source,
            })?;

        self.enabled.set(true);
        self.schedule.set(cron.describe());
        self.next_date.set(timestamp(next));

        self.job = Some(tokio::spawn(run(
            cron,
            next,
            self.pending.clone(),
            self.waker.clone(),
        )));

        Ok(())
    }

    fn async_handler(&mut self) {
        let Reported { ticks, next_date } = self.pending.take();

        if let Some(next_date) = next_date {
            self.next_date.set(timestamp(next_date));
        }

        for _ in 0..ticks {
            if !*self.enabled.get() {
                tracing::debug!("skipping trigger, the scheduler is disabled");
                continue;
            }

            self.trigger.set(true);
            self.trigger.set(false);
        }
    }
}

#[mylife_actions]
impl Scheduler {
    #[mylife_action(
        description = "Permet de désactiver le scheduler. Le trigger reste alors à \"false\""
    )]
    fn disable(&mut self, arg: bool) {
        self.enabled.set(!arg);
    }
}

impl Drop for Scheduler {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.abort();
        }
    }
}

/// What the job has reached and the component has not collected.
#[derive(Debug, Default)]
struct Reported {
    ticks: usize,
    next_date: Option<DateTime<Local>>,
}

#[derive(Debug, Clone, Default)]
struct Pending(Arc<Mutex<Reported>>);

impl Pending {
    fn take(&self) -> Reported {
        std::mem::take(&mut *self.0.lock().expect("the schedule report is poisoned"))
    }

    fn tick(&self, next_date: DateTime<Local>) {
        let mut reported = self.0.lock().expect("the schedule report is poisoned");

        reported.ticks += 1;
        reported.next_date = Some(next_date);
    }
}

/// Waits out the schedule, waking the component on each occurrence.
///
/// Each occurrence is counted from the previous one rather than from the
/// clock, so an occurrence is never served twice and the job does not drift.
async fn run(cron: Cron, first: DateTime<Local>, pending: Pending, waker: WakeHandle) {
    let mut next = first;

    loop {
        let delay = (next - Local::now()).to_std().unwrap_or(Duration::ZERO);
        tokio::time::sleep(delay).await;

        let Ok(following) = cron.find_next_occurrence(&next, false) else {
            tracing::error!(pattern = %cron.pattern.to_string(), "the schedule has no further occurrence");
            return;
        };

        tracing::debug!(%next, %following, "schedule reached");

        pending.tick(following);
        waker.wake();

        next = following;
    }
}

/// The milliseconds since the epoch a browser reads as a date.
fn timestamp(date: DateTime<Local>) -> f64 {
    date.timestamp_millis() as f64
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::{Local, TimeZone};
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use super::*;

    const PLUGIN: &str = "logic-timers.scheduler";

    /// A six field pattern, seconds first, so a test reaches an occurrence
    /// inside the window the harness allows.
    ///
    /// A paused clock holds the wall clock still while the sleeps still run,
    /// so each occurrence falls further behind the one before it. That is why
    /// the waits below are far longer than the pattern suggests.
    const EVERY_SECOND: &str = "* * * * * *";

    fn next_date(value: Value) -> f64 {
        value.as_float().expect("nextDate is a float")
    }

    #[tokio::test(start_paused = true)]
    async fn it_publishes_what_its_schedule_means_and_when_it_is_next_due() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("cron", "0 7 * * *")
            .start()
            .await;

        assert_eq!(component.state("enabled").await, Value::Bool(true));
        assert_eq!(component.state("trigger").await, Value::Bool(false));

        let schedule = component.state("schedule").await;
        let schedule = schedule.as_text().expect("schedule is a text");
        assert!(schedule.contains("07:00"), "{schedule}");

        let due = next_date(component.state("nextDate").await);
        assert!(due > Local::now().timestamp_millis() as f64, "{due}");

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn it_pulses_its_trigger_when_the_schedule_comes_round() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("cron", EVERY_SECOND)
            .start()
            .await;

        let first = next_date(component.state("nextDate").await);

        component
            .wait_changes(
                "trigger",
                &[Value::Bool(false), Value::Bool(true), Value::Bool(false)],
            )
            .await;

        let second = next_date(component.state("nextDate").await);
        assert_eq!(second - first, 1000.0, "{first} then {second}");

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_disabled_scheduler_keeps_its_dates_and_holds_its_trigger() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("cron", EVERY_SECOND)
            .start()
            .await;

        component.action("disable", Value::Bool(true));
        component.wait_state("enabled", Value::Bool(false)).await;

        let first = next_date(component.state("nextDate").await);

        // Long enough for several occurrences to come and go.
        tokio::time::sleep(Duration::from_secs(10)).await;

        assert_eq!(component.changes("trigger"), vec![Value::Bool(false)]);
        assert!(
            next_date(component.state("nextDate").await) > first,
            "the next date stands still"
        );

        component.action("disable", Value::Bool(false));
        component.wait_state("enabled", Value::Bool(true)).await;

        tokio::time::sleep(Duration::from_secs(60)).await;

        let changes = component.changes("trigger");
        assert!(changes.len() >= 3, "{changes:?}");
        assert_eq!(
            &changes[..3],
            [Value::Bool(false), Value::Bool(true), Value::Bool(false)]
        );

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_schedule_that_does_not_read_refuses_to_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("cron", "every tuesday")
            .try_start()
            .await
            .expect_err("a schedule that does not read must not start")
            .to_string();

        assert!(
            error.contains("'every tuesday' is not a cron schedule"),
            "{error}"
        );

        env.terminate().await;
    }

    #[test]
    fn a_date_becomes_the_timestamp_a_browser_reads() {
        let date = Local.timestamp_millis_opt(1_764_000_000_000).unwrap();

        assert_eq!(timestamp(date), 1_764_000_000_000.0);
    }
}
