use std::sync::{Arc, Mutex};

use chrono::{DateTime, Local, Utc};
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use thiserror::Error;
use tokio::task::JoinHandle;

use crate::engine::{Store, Subscription, clock, stores};
use crate::sky::{self, BadTiming, Occurrence, Place, Timing, UnknownEvent};

#[derive(Debug, Error)]
pub enum BadEvent {
    #[error(transparent)]
    Event(#[from] UnknownEvent),

    #[error(transparent)]
    Timing(#[from] BadTiming),
}

/// The scheduler of `logic-timers`, with the sun in place of a cron pattern.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Impulsion à un moment solaire (lever, coucher, midi, aube, crépuscule), avec décalage et bornes horaires",
    usage = "logic"
)]
pub struct Event {
    #[mylife_config(description = "Clé de la localisation à suivre")]
    key: String,

    #[mylife_config(
        description = "Moment : sunrise, sunset, noon, civil-dawn, civil-dusk, nautical-dawn, nautical-dusk, astronomical-dawn, astronomical-dusk"
    )]
    event: String,

    #[mylife_config(description = "Décalage en minutes, négatif pour avancer, 12 heures au plus")]
    offset: i64,

    #[mylife_config(
        description = "Jamais avant cette heure, format HH:MM, vide pour aucune limite"
    )]
    earliest: String,

    #[mylife_config(
        description = "Jamais après cette heure, format HH:MM, vide pour aucune limite"
    )]
    latest: String,

    #[mylife_state(description = "Indique si le déclencheur est actif")]
    enabled: State<bool>,

    #[mylife_state(description = "Sortie du déclencheur, une impulsion à chaque occurrence")]
    trigger: State<bool>,

    #[mylife_state(
        description = "Date du prochain déclenchement, au 1er janvier 1970 tant que la localisation manque"
    )]
    next_date: State<DateTime<Local>>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
    plan: Option<Plan>,
    job: Option<Job>,
}

/// What the config asks for, once read.
#[derive(Debug, Clone, Copy)]
struct Plan {
    occurrence: Occurrence,
    timing: Timing,
}

/// The task waiting out one place's occurrences. Dropping it stops it.
#[derive(Debug)]
struct Job {
    place: Place,
    pending: Pending,
    handle: JoinHandle<()>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

impl MylifePluginHooks for Event {
    type Error = BadEvent;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            event: String::new(),
            offset: 0,
            earliest: String::new(),
            latest: String::new(),
            enabled: Default::default(),
            trigger: Default::default(),
            next_date: Default::default(),
            waker,
            store: None,
            subscription: None,
            plan: None,
            job: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.plan = Some(Plan {
            occurrence: self.event.parse()?,
            timing: Timing::new(self.offset, &self.earliest, &self.latest)?,
        });

        self.enabled.set(true);

        let store = stores::acquire(&self.key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));

        self.store = Some(store);

        // The location may have started first.
        self.follow_place();

        Ok(())
    }

    fn async_handler(&mut self) {
        let Reported { ticks, next_date } = self
            .job
            .as_ref()
            .map(|job| job.pending.take())
            .unwrap_or_default();

        if let Some(next_date) = next_date {
            self.next_date.set(next_date.with_timezone(&Local));
        }

        for _ in 0..ticks {
            if !*self.enabled.get() {
                tracing::debug!("skipping trigger, the event is disabled");
                continue;
            }

            self.trigger.set(true);
            self.trigger.set(false);
        }

        self.follow_place();
    }
}

impl Event {
    /// Starts a job for the place the key now stands at, unless the one
    /// running already serves it.
    fn follow_place(&mut self) {
        let place = self.store.as_ref().and_then(|store| store.place());

        if self.job.as_ref().map(|job| job.place) == place {
            return;
        }

        self.job = None;

        let (Some(place), Some(Plan { occurrence, timing })) = (place, self.plan) else {
            self.forget_next_date();
            return;
        };

        let next = move |after| sky::next_firing(place, occurrence, timing, after, &Local);

        let Some(first) = next(Utc::now()) else {
            tracing::error!(?occurrence, ?place, "the sun never comes to this event");
            self.forget_next_date();
            return;
        };

        self.next_date.set(first.with_timezone(&Local));

        let pending = Pending::default();
        let notify = {
            let waker = self.waker.clone();
            move || waker.wake()
        };

        self.job = Some(Job {
            place,
            pending: pending.clone(),
            handle: tokio::spawn(run(next, first, pending, notify)),
        });
    }

    fn forget_next_date(&mut self) {
        if *self.next_date.get() != DateTime::<Local>::default() {
            self.next_date.set(Default::default());
        }
    }
}

#[mylife_actions]
impl Event {
    #[mylife_action(
        description = "Permet de désactiver le déclencheur. Le trigger reste alors à \"false\""
    )]
    fn disable(&mut self, arg: bool) {
        self.enabled.set(!arg);
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        self.job = None;

        let Some(store) = self.store.take() else {
            return;
        };

        if let Some(subscription) = self.subscription.take() {
            store.unsubscribe(subscription);
        }

        drop(store);
        stores::release(&self.key);
    }
}

/// What the job has reached and the component has not collected.
#[derive(Debug, Default)]
struct Reported {
    ticks: usize,
    next_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
struct Pending(Arc<Mutex<Reported>>);

impl Pending {
    fn take(&self) -> Reported {
        std::mem::take(&mut *self.0.lock().expect("the event report is poisoned"))
    }

    fn tick(&self, next_date: DateTime<Utc>) {
        let mut reported = self.0.lock().expect("the event report is poisoned");

        reported.ticks += 1;
        reported.next_date = Some(next_date);
    }
}

/// Waits out the occurrences `next` gives, reporting each one reached.
///
/// The following occurrence is searched from the clock, which is at or past
/// the one just reached, so that one is never served twice, and a clock set
/// forward past several occurrences fires once rather than once for each.
async fn run<Next, Notify>(next: Next, first: DateTime<Utc>, pending: Pending, notify: Notify)
where
    Next: Fn(DateTime<Utc>) -> Option<DateTime<Utc>>,
    Notify: Fn(),
{
    let mut due = first;

    loop {
        clock::until(due).await;

        let Some(following) = next(Utc::now().max(due)) else {
            tracing::error!(%due, "the sun comes to this event no more");
            return;
        };

        tracing::debug!(%due, %following, "event reached");

        pending.tick(following);
        notify();

        due = following;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use chrono::TimeDelta;
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use super::*;
    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "logic-sun.event";

    fn unset() -> Value {
        Value::Datetime(DateTime::<Utc>::default())
    }

    #[tokio::test]
    async fn it_waits_for_its_location_and_lets_it_go() {
        let env = TestEnv::new().await;

        let event = env
            .component(PLUGIN)
            .config("key", "sun-event-follow")
            .config("event", "sunset")
            .config("offset", 0)
            .config("earliest", "")
            .config("latest", "22:30")
            .start()
            .await;

        assert_eq!(event.state("nextDate").await, unset());
        assert_eq!(event.state("enabled").await, Value::Bool(true));

        let location = env
            .component("logic-sun.location")
            .config("key", "sun-event-follow")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .start()
            .await;

        let now = Utc::now();
        event
            .wait_state_where("nextDate", "within a day", |value| {
                value
                    .as_datetime()
                    .is_some_and(|date| date > now && date - now <= TimeDelta::days(1))
            })
            .await;

        location.terminate().await;
        event.wait_state("nextDate", unset()).await;

        event.terminate().await;
        env.terminate().await;

        assert!(!is_held("sun-event-follow"));
    }

    #[tokio::test]
    async fn it_picks_up_a_location_already_there() {
        let env = TestEnv::new().await;

        let location = env
            .component("logic-sun.location")
            .config("key", "sun-event-late")
            .config("latitude", 48.86)
            .config("longitude", 2.35)
            .start()
            .await;

        let event = env
            .component(PLUGIN)
            .config("key", "sun-event-late")
            .config("event", "noon")
            .config("offset", 0)
            .config("earliest", "")
            .config("latest", "")
            .start()
            .await;

        let next_date = event.state("nextDate").await;
        assert!(
            next_date.as_datetime().unwrap() > Utc::now(),
            "{next_date:?}"
        );

        event.terminate().await;
        location.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_can_be_disabled() {
        let env = TestEnv::new().await;

        let event = env
            .component(PLUGIN)
            .config("key", "sun-event-disabled")
            .config("event", "sunrise")
            .config("offset", 0)
            .config("earliest", "")
            .config("latest", "")
            .start()
            .await;

        event.action("disable", Value::Bool(true));
        event.wait_state("enabled", Value::Bool(false)).await;

        event.action("disable", Value::Bool(false));
        event.wait_state("enabled", Value::Bool(true)).await;

        event.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_refuses_a_config_it_cannot_honour() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "sun-event-bad")
            .config("event", "sunsett")
            .config("offset", 0)
            .config("earliest", "")
            .config("latest", "")
            .try_start()
            .await
            .expect_err("an unknown event must not start")
            .to_string();

        assert!(error.contains("'sunsett' is not a sun event"), "{error}");

        let error = env
            .component(PLUGIN)
            .config("key", "sun-event-bad")
            .config("event", "sunset")
            .config("offset", 0)
            .config("earliest", "22:00")
            .config("latest", "07:00")
            .try_start()
            .await
            .expect_err("crossed bounds must not start")
            .to_string();

        assert!(
            error.contains("earliest 22:00:00 is after latest 07:00:00"),
            "{error}"
        );
        assert!(!is_held("sun-event-bad"));

        env.terminate().await;
    }

    #[tokio::test]
    async fn the_job_reports_each_occurrence_and_the_one_after() {
        let step = TimeDelta::milliseconds(100);
        let pending = Pending::default();
        let notified = Arc::new(AtomicUsize::new(0));

        let job = tokio::spawn(run(
            move |after| Some(after + step),
            Utc::now() + step,
            pending.clone(),
            {
                let notified = notified.clone();
                move || {
                    notified.fetch_add(1, Ordering::Relaxed);
                }
            },
        ));

        tokio::time::sleep(Duration::from_millis(450)).await;
        job.abort();

        let reported = pending.take();
        assert!(reported.ticks >= 2, "{reported:?}");
        assert_eq!(notified.load(Ordering::Relaxed), reported.ticks);
        assert!(
            reported.next_date.unwrap() > Utc::now() - step,
            "{reported:?}"
        );
    }
}
