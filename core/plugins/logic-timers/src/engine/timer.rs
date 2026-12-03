use std::{
    mem,
    sync::{Arc, Mutex},
    time::Duration,
};

use core_plugin_runtime::WakeHandle;
use tokio::{task::JoinHandle, time::Instant};

use super::program::{BROADCAST_OUTPUTS, ParseValue, Program, ProgramError, Step};

/// How often a running program reports its progress while it waits.
const PROGRESS_TICK: Duration = Duration::from_secs(1);

/// What a timer asks its component to publish. The component owns the states,
/// so the engine says what changed and the plugin puts it where it belongs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect<Value> {
    Output { index: usize, value: Value },
    Running(bool),
    Progress { percent: i64, elapsed: Duration },
}

/// The three programs of a smart timer and the one run that may be in flight.
///
/// Only the trigger program can wait, so it runs as a task and reports back
/// through `poll`. The init and cancel programs are a list of outputs and
/// nothing else, so they produce their effects there and then.
#[derive(Debug)]
pub struct SmartTimer<Value> {
    init_program: Program<Value>,
    trigger_program: Arc<Program<Value>>,
    cancel_program: Program<Value>,
    waker: WakeHandle,
    run: Option<Run<Value>>,
}

impl<Value: Copy + Send + Sync + 'static> SmartTimer<Value> {
    pub fn new(
        waker: WakeHandle,
        init_source: &str,
        trigger_source: &str,
        cancel_source: &str,
        parse_value: ParseValue<Value>,
    ) -> Result<Self, ProgramError> {
        Ok(Self {
            init_program: Program::parse(init_source, false, parse_value)?,
            trigger_program: Arc::new(Program::parse(trigger_source, true, parse_value)?),
            cancel_program: Program::parse(cancel_source, false, parse_value)?,
            waker,
            run: None,
        })
    }

    /// How long the trigger program takes, which is what its progress counts
    /// against.
    pub fn total_time(&self) -> Duration {
        self.trigger_program.total_time()
    }

    /// The outputs the component starts on.
    pub fn init(&self) -> Vec<Effect<Value>> {
        outputs_of(&self.init_program)
    }

    /// Stop whatever is running and start the trigger program again.
    pub fn trigger(&mut self) -> Vec<Effect<Value>> {
        let mut effects = self.clear();
        effects.extend(self.start());
        effects
    }

    /// Stop whatever is running. Does nothing when nothing runs, so the cancel
    /// program only reaches the outputs where it interrupted something.
    pub fn cancel(&mut self) -> Vec<Effect<Value>> {
        self.clear()
    }

    pub fn toggle(&mut self) -> Vec<Effect<Value>> {
        if self.run.is_some() {
            self.clear()
        } else {
            self.start()
        }
    }

    /// What the running program has produced since the last call, which the
    /// component collects on the wake the program posted.
    pub fn poll(&mut self) -> Vec<Effect<Value>> {
        let Some(run) = &self.run else {
            return Vec::new();
        };

        let (effects, finished) = run.take();

        if finished {
            self.run = None;
        }

        effects
    }

    fn start(&mut self) -> Vec<Effect<Value>> {
        let pending: Pending<Value> = Arc::new(Mutex::new(Reported::default()));

        let handle = tokio::spawn(execute(
            self.trigger_program.clone(),
            pending.clone(),
            self.waker.clone(),
        ));

        self.run = Some(Run { pending, handle });

        vec![Effect::Running(true)]
    }

    /// Drops the run in flight along with everything it has reported and not
    /// yet been collected for, so an interrupted program leaves the outputs to
    /// the cancel program.
    fn clear(&mut self) -> Vec<Effect<Value>> {
        let Some(run) = self.run.take() else {
            return Vec::new();
        };

        run.handle.abort();

        let mut effects = vec![
            Effect::Running(false),
            Effect::Progress {
                percent: 0,
                elapsed: Duration::ZERO,
            },
        ];

        effects.extend(outputs_of(&self.cancel_program));
        effects
    }
}

impl<Value> Drop for SmartTimer<Value> {
    fn drop(&mut self) {
        if let Some(run) = &self.run {
            run.handle.abort();
        }
    }
}

/// What a running program has reported and the component has not collected.
#[derive(Debug)]
struct Reported<Value> {
    effects: Vec<Effect<Value>>,
    finished: bool,
}

impl<Value> Default for Reported<Value> {
    fn default() -> Self {
        Self {
            effects: Vec::new(),
            finished: false,
        }
    }
}

type Pending<Value> = Arc<Mutex<Reported<Value>>>;

#[derive(Debug)]
struct Run<Value> {
    pending: Pending<Value>,
    handle: JoinHandle<()>,
}

impl<Value> Run<Value> {
    fn take(&self) -> (Vec<Effect<Value>>, bool) {
        let mut reported = self.pending.lock().expect("the timer report is poisoned");

        (mem::take(&mut reported.effects), reported.finished)
    }
}

fn report<Value>(
    pending: &Pending<Value>,
    waker: &WakeHandle,
    effects: impl IntoIterator<Item = Effect<Value>>,
) {
    pending
        .lock()
        .expect("the timer report is poisoned")
        .effects
        .extend(effects);

    waker.wake();
}

/// Walks a program, reporting its outputs as it reaches them and its progress
/// while it waits. Aborted in place when the run is cleared, which is why the
/// effects of an interrupted run are dropped rather than collected.
async fn execute<Value: Copy + Send + 'static>(
    program: Arc<Program<Value>>,
    pending: Pending<Value>,
    waker: WakeHandle,
) {
    let started = Instant::now();
    let total_time = program.total_time();

    for step in program.steps() {
        match step {
            Step::Wait(delay) => {
                // Sliced, so a long wait still reports progress on its way.
                let mut remaining = *delay;

                while !remaining.is_zero() {
                    let slice = remaining.min(PROGRESS_TICK);
                    remaining -= slice;

                    tokio::time::sleep(slice).await;
                    report(&pending, &waker, [progress(total_time, started.elapsed())]);
                }

                tracing::trace!(?delay, "wait step done");
            }

            Step::SetOutput { index, value } => report(
                &pending,
                &waker,
                [Effect::Output {
                    index: *index,
                    value: *value,
                }],
            ),

            Step::SetAllOutputs(value) => report(
                &pending,
                &waker,
                (0..BROADCAST_OUTPUTS).map(|index| Effect::Output {
                    index,
                    value: *value,
                }),
            ),
        }
    }

    report(
        &pending,
        &waker,
        [
            Effect::Running(false),
            Effect::Progress {
                percent: 0,
                elapsed: Duration::ZERO,
            },
        ],
    );

    pending
        .lock()
        .expect("the timer report is poisoned")
        .finished = true;

    waker.wake();
}

fn progress<Value>(total_time: Duration, elapsed: Duration) -> Effect<Value> {
    let percent = if total_time.is_zero() {
        0
    } else {
        (elapsed.as_secs_f64() / total_time.as_secs_f64() * 100.0).round() as i64
    };

    Effect::Progress {
        percent: percent.clamp(0, 100),
        elapsed,
    }
}

fn outputs_of<Value: Copy>(program: &Program<Value>) -> Vec<Effect<Value>> {
    program
        .steps()
        .iter()
        .flat_map(|step| match step {
            Step::SetOutput { index, value } => vec![Effect::Output {
                index: *index,
                value: *value,
            }],

            Step::SetAllOutputs(value) => (0..BROADCAST_OUTPUTS)
                .map(|index| Effect::Output {
                    index,
                    value: *value,
                })
                .collect(),

            Step::Wait(_) => Vec::new(),
        })
        .collect()
}
