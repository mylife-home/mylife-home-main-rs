use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Mutex;

use tokio::sync::mpsc;

use super::device::{Device, DeviceState};

/// Something a component asks the gateway to do.
///
/// Components do not hold the connection. They post one of these and the task
/// behind the store carries it out, so a component never waits on the network
/// and never has to be told the connection went away mid-action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Moves a device, zero closed and 100 open.
    SetPosition { node: u8, position: u8 },

    /// Stops a device where it is.
    Stop { node: u8 },

    /// Runs the mode every actuator supports.
    Mode { node: u8 },

    /// Restarts the gateway.
    Reboot,
}

/// Told when the store changes. A component passes one that wakes it.
pub type Notify = Box<dyn Fn() + Send + Sync>;

/// Identifies a component's interest in the store, so it can be withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subscription(u64);

#[derive(Debug, Default)]
struct Contents {
    online: bool,
    /// By the name entered on the gateway, which is what a component
    /// configures.
    devices: HashMap<String, Device>,
    /// By node index.
    states: HashMap<u8, DeviceState>,
    /// Node indexes the gateway is currently moving.
    executing: HashSet<u8>,
}

/// What a box's components share.
///
/// A box component owns the connection and writes here. Shutter components
/// read here and are woken when it changes. Neither knows about the other,
/// and either may come and go while the other runs.
///
/// Components are woken rather than handed the change, so one that wakes late
/// reads the current state instead of replaying a queue. A missed wake costs
/// nothing and a doubled one does no harm.
#[derive(Default)]
pub struct Store {
    contents: Mutex<Contents>,
    subscribers: Mutex<Vec<(Subscription, Notify)>>,
    next_subscription: Mutex<u64>,
    commands: Mutex<Option<mpsc::UnboundedSender<Command>>>,
}

impl fmt::Debug for Store {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let subscribers = self
            .subscribers
            .lock()
            .map(|subscribers| subscribers.len())
            .unwrap_or_default();

        f.debug_struct("Store")
            .field("contents", &self.contents)
            .field("subscribers", &subscribers)
            .finish_non_exhaustive()
    }
}

impl Store {
    /// Asks to be told whenever the contents change.
    pub fn subscribe(&self, notify: Notify) -> Subscription {
        let subscription = {
            let mut next = self
                .next_subscription
                .lock()
                .expect("the store is poisoned");
            *next += 1;
            Subscription(*next)
        };

        self.subscribers
            .lock()
            .expect("the store is poisoned")
            .push((subscription, notify));

        subscription
    }

    pub fn unsubscribe(&self, subscription: Subscription) {
        self.subscribers
            .lock()
            .expect("the store is poisoned")
            .retain(|(existing, _)| *existing != subscription);
    }

    pub fn online(&self) -> bool {
        self.contents.lock().expect("the store is poisoned").online
    }

    /// The device of that name, if the gateway has reported one.
    pub fn device(&self, name: &str) -> Option<Device> {
        self.contents
            .lock()
            .expect("the store is poisoned")
            .devices
            .get(name)
            .cloned()
    }

    /// The indexes of every known device, which is what a status request
    /// asks about.
    pub fn device_indexes(&self) -> Vec<u8> {
        self.contents
            .lock()
            .expect("the store is poisoned")
            .devices
            .values()
            .map(|device| device.index)
            .collect()
    }

    /// Whether the gateway is moving this device right now.
    pub fn executing(&self, index: u8) -> bool {
        self.contents
            .lock()
            .expect("the store is poisoned")
            .executing
            .contains(&index)
    }

    pub fn set_executing(&self, index: u8, executing: bool) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            let changed = if executing {
                contents.executing.insert(index)
            } else {
                contents.executing.remove(&index)
            };

            if !changed {
                return;
            }
        }

        self.wake();
    }

    /// Records one device's position, as a movement reports it.
    pub fn set_state(&self, state: DeviceState) {
        self.set_states(vec![state]);
    }

    pub fn state(&self, index: u8) -> Option<DeviceState> {
        self.contents
            .lock()
            .expect("the store is poisoned")
            .states
            .get(&index)
            .copied()
    }

    /// Posts a command, or drops it when no box component is running.
    ///
    /// A shutter configured against a box that is not there is a mistake in
    /// the configuration rather than something to stop for.
    pub fn execute(&self, command: Command) {
        let commands = self.commands.lock().expect("the store is poisoned");

        let Some(sender) = commands.as_ref() else {
            tracing::warn!(?command, "no box is running, so this goes nowhere");
            return;
        };

        if sender.send(command).is_err() {
            tracing::warn!(?command, "the box stopped before this could be carried out");
        }
    }

    /// Points the store at the task that carries out commands.
    pub fn attach(&self, commands: mpsc::UnboundedSender<Command>) {
        *self.commands.lock().expect("the store is poisoned") = Some(commands);
    }

    /// Takes the task away, which is what stops it: it ends once no command
    /// can reach it.
    pub fn detach(&self) {
        *self.commands.lock().expect("the store is poisoned") = None;

        self.set_online(false);
        self.clear_devices();
    }

    pub fn set_online(&self, online: bool) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            if contents.online == online {
                return;
            }

            contents.online = online;
        }

        self.wake();
    }

    /// Replaces the devices with what the gateway just reported.
    pub fn set_devices(&self, devices: Vec<Device>) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            let replacement: HashMap<String, Device> = devices
                .into_iter()
                .map(|device| (device.name.clone(), device))
                .collect();

            if contents.devices == replacement {
                return;
            }

            // A device that is gone takes its state with it, so a component
            // that finds it again does not read a stale position.
            contents
                .states
                .retain(|index, _| replacement.values().any(|device| device.index == *index));

            contents.devices = replacement;
        }

        self.wake();
    }

    /// Records where devices are, keeping only what changed.
    pub fn set_states(&self, states: Vec<DeviceState>) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");
            let mut changed = false;

            for state in states {
                if contents.states.insert(state.index, state) != Some(state) {
                    changed = true;
                }
            }

            if !changed {
                return;
            }
        }

        self.wake();
    }

    fn clear_devices(&self) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            if contents.devices.is_empty()
                && contents.states.is_empty()
                && contents.executing.is_empty()
            {
                return;
            }

            contents.devices.clear();
            contents.states.clear();
            contents.executing.clear();
        }

        self.wake();
    }

    fn wake(&self) {
        for (_, notify) in self
            .subscribers
            .lock()
            .expect("the store is poisoned")
            .iter()
        {
            notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::gateway::ActuatorType;

    use super::*;

    /// Counts how often the store asked to be looked at again.
    fn counting_notify() -> (Notify, Arc<AtomicUsize>) {
        let wakes = Arc::new(AtomicUsize::new(0));

        let notify: Notify = Box::new({
            let wakes = wakes.clone();
            move || {
                wakes.fetch_add(1, Ordering::Relaxed);
            }
        });

        (notify, wakes)
    }

    fn device(index: u8, name: &str) -> Device {
        Device {
            index,
            name: String::from(name),
            address: 0x010203,
            actuator_type: ActuatorType::RollerShutter,
        }
    }

    #[test]
    fn hands_back_what_was_put_in() {
        let store = Store::default();

        store.set_devices(vec![device(4, "bed")]);
        store.set_states(vec![DeviceState {
            index: 4,
            position: 60,
        }]);

        assert_eq!(store.device("bed").unwrap().index, 4);
        assert_eq!(store.state(4).unwrap().position, 60);
        assert_eq!(store.device_indexes(), vec![4]);
    }

    #[test]
    fn knows_nothing_of_a_device_it_was_not_told_about() {
        let store = Store::default();

        assert!(store.device("bed").is_none());
        assert!(store.state(4).is_none());
        assert!(!store.online());
        assert!(!store.executing(4));
    }

    #[test]
    fn wakes_a_subscriber_when_something_changes() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        store.subscribe(notify);

        store.set_online(true);
        assert_eq!(wakes.load(Ordering::Relaxed), 1);

        store.set_devices(vec![device(4, "bed")]);
        assert_eq!(wakes.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn stays_quiet_when_nothing_changed() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        store.subscribe(notify);

        store.set_online(true);
        store.set_online(true);

        store.set_devices(vec![device(4, "bed")]);
        store.set_devices(vec![device(4, "bed")]);

        store.set_states(vec![DeviceState {
            index: 4,
            position: 60,
        }]);
        store.set_states(vec![DeviceState {
            index: 4,
            position: 60,
        }]);

        assert_eq!(wakes.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn stops_waking_a_subscriber_that_withdrew() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        let subscription = store.subscribe(notify);
        store.unsubscribe(subscription);

        store.set_online(true);

        assert_eq!(wakes.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn drops_the_state_of_a_device_that_left() {
        let store = Store::default();

        store.set_devices(vec![device(4, "bed")]);
        store.set_states(vec![DeviceState {
            index: 4,
            position: 60,
        }]);

        store.set_devices(vec![device(9, "kitchen")]);

        assert!(store.state(4).is_none());
    }

    #[test]
    fn forgets_everything_once_its_box_goes() {
        let store = Store::default();

        store.set_online(true);
        store.set_devices(vec![device(4, "bed")]);
        store.set_executing(4, true);

        store.detach();

        assert!(!store.online());
        assert!(store.device("bed").is_none());
        assert!(!store.executing(4));
    }

    #[test]
    fn lets_a_command_go_when_no_box_is_running() {
        Store::default().execute(Command::Reboot);
    }

    #[tokio::test]
    async fn carries_a_command_to_the_task_behind_it() {
        let store = Store::default();
        let (sender, mut commands) = mpsc::unbounded_channel();

        store.attach(sender);
        store.execute(Command::Reboot);

        assert_eq!(commands.recv().await, Some(Command::Reboot));
    }
}
