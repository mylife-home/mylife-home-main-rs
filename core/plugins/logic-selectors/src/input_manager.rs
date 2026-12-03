use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use core_plugin_runtime::WakeHandle;
use tokio::{task::JoinHandle, time::Instant};

/// A press shorter than this is a short one, written `s`; anything longer is
/// a long one, written `l`.
const SHORT_PRESS: Duration = Duration::from_millis(500);

/// How long after a release the sequence is taken to be over, so `ss` is a
/// double press rather than two single ones.
const INPUT_END: Duration = Duration::from_millis(300);

/// Turns a stream of presses and releases into the sequences a component
/// declares, as `s` for a short press and `l` for a long one: `ss` is a
/// double press, `l` a held one.
///
/// A sequence only ends once the input has been quiet for `INPUT_END`, which
/// no action can tell on its own. The wait therefore runs as a task that wakes
/// the component, and the component collects the outcome with `take_finished`
/// from its async handler.
#[derive(Debug)]
pub struct InputManager {
    triggers: HashMap<String, usize>,
    event_stack: String,
    last_down: Option<Instant>,
    end_wait: Option<JoinHandle<()>>,
    expired: Arc<AtomicBool>,
    waker: WakeHandle,
}

impl InputManager {
    pub fn new(waker: WakeHandle) -> Self {
        Self {
            triggers: HashMap::new(),
            event_stack: String::new(),
            last_down: None,
            end_wait: None,
            expired: Arc::new(AtomicBool::new(false)),
            waker,
        }
    }

    /// Declare the sequences that select one output, as `"l ss"` or `"l|ss"`.
    pub fn add_triggers(&mut self, input: &str, output: usize) {
        for trigger in input.split([' ', '|']).filter(|part| !part.is_empty()) {
            self.triggers.insert(trigger.to_owned(), output);
        }
    }

    pub fn down(&mut self) {
        self.cancel_wait();
        self.last_down = Some(Instant::now());
    }

    pub fn up(&mut self) {
        self.cancel_wait();

        // A release with no press behind it, which a component can see when it
        // starts between the two.
        let Some(down) = self.last_down.take() else {
            self.event_stack.clear();
            return;
        };

        let press = if down.elapsed() < SHORT_PRESS {
            's'
        } else {
            'l'
        };
        self.event_stack.push(press);

        let expired = self.expired.clone();
        let waker = self.waker.clone();

        self.end_wait = Some(tokio::spawn(async move {
            tokio::time::sleep(INPUT_END).await;
            expired.store(true, Ordering::Relaxed);
            waker.wake();
        }));
    }

    /// The output the sequence selects, once the input has ended. `None` while
    /// the sequence is still open, and for one that matches no trigger.
    pub fn take_finished(&mut self) -> Option<usize> {
        if !self.expired.swap(false, Ordering::Relaxed) {
            return None;
        }

        self.end_wait = None;
        let output = self.triggers.get(&self.event_stack).copied();

        tracing::debug!(sequence = self.event_stack, output, "input ended");
        self.event_stack.clear();

        output
    }

    /// Drops a wait that is no longer the current one, and with it the wake it
    /// may already have posted.
    fn cancel_wait(&mut self) {
        if let Some(handle) = self.end_wait.take() {
            handle.abort();
        }

        self.expired.store(false, Ordering::Relaxed);
    }
}

impl Drop for InputManager {
    fn drop(&mut self) {
        self.cancel_wait();
    }
}
