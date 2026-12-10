use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::itv2::{PartitionFlag, StatusWord, ZoneFlag};

/// Told when the store changes. A component passes one that wakes it.
pub type Notify = Box<dyn Fn() + Send + Sync>;

/// Identifies a component's interest in the store, so it can be withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subscription(u64);

/// What the panel calls a partition or a zone.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum Label {
    /// Not read yet, or the last read failed. To be asked for.
    #[default]
    Unread,

    /// The panel answered, and there is no name to have. Zones a panel is
    /// configured with but nobody uses come back like this.
    Unnamed,

    Named(String),
}

/// One partition or zone: what the panel calls it, and where it stands.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Entry {
    label: Label,
    status: Option<StatusWord>,
}

#[derive(Debug, Default)]
struct Contents {
    connected: bool,
    /// By the number the panel gives it.
    partitions: HashMap<usize, Entry>,
    zones: HashMap<usize, Entry>,
}

impl Contents {
    /// The entry a component's configured label names.
    ///
    /// Found by looking rather than by a second map keyed on the label: a
    /// panel has a handful of partitions and a few dozen zones, and one map
    /// cannot fall out of step with itself.
    fn by_label<'a>(entries: &'a HashMap<usize, Entry>, label: &str) -> Option<&'a Entry> {
        entries
            .values()
            .find(|entry| matches!(&entry.label, Label::Named(name) if name == label))
    }
}

/// What a panel's components share.
///
/// A connection component owns the link and writes here. Partition and zone
/// components read here and are woken when it changes. Neither knows about
/// the other.
#[derive(Default)]
pub struct Store {
    contents: Mutex<Contents>,
    subscribers: Mutex<Vec<(Subscription, Notify)>>,
    next_subscription: AtomicU64,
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
        // Only has to be unique: what it guards is the subscriber list, and
        // that has a lock of its own.
        let subscription = Subscription(self.next_subscription.fetch_add(1, Ordering::Relaxed));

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

    pub fn connected(&self) -> bool {
        self.contents
            .lock()
            .expect("the store is poisoned")
            .connected
    }

    /// Whether a partition reports that flag.
    ///
    /// A label no partition answers to, or one whose status has not arrived,
    /// reports nothing set rather than refusing: a component configured
    /// against a label the panel does not have is a mistake in the
    /// configuration, not something to stop for.
    pub fn partition_flag(&self, label: &str, flag: PartitionFlag) -> bool {
        let contents = self.contents.lock().expect("the store is poisoned");

        Contents::by_label(&contents.partitions, label)
            .and_then(|entry| entry.status.as_ref())
            .is_some_and(|status| status.partition(flag))
    }

    /// Whether a zone reports that flag.
    pub fn zone_flag(&self, label: &str, flag: ZoneFlag) -> bool {
        let contents = self.contents.lock().expect("the store is poisoned");

        Contents::by_label(&contents.zones, label)
            .and_then(|entry| entry.status.as_ref())
            .is_some_and(|status| status.zone(flag))
    }

    /// The partitions the panel reported, which is what to ask the status of.
    pub fn partition_numbers(&self) -> Vec<usize> {
        let contents = self.contents.lock().expect("the store is poisoned");
        let mut numbers: Vec<usize> = contents.partitions.keys().copied().collect();
        numbers.sort_unstable();

        numbers
    }

    /// Partitions whose label has not been read yet.
    pub fn partitions_without_label(&self) -> Vec<usize> {
        self.without_label(|contents| &contents.partitions)
    }

    /// Zones whose label has not been read yet.
    pub fn zones_without_label(&self) -> Vec<usize> {
        self.without_label(|contents| &contents.zones)
    }

    pub fn set_connected(&self, connected: bool) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            if contents.connected == connected {
                return;
            }

            contents.connected = connected;
        }

        self.wake();
    }

    /// Records which partitions the panel has, keeping what is known about
    /// the ones that remain.
    pub fn set_partitions(&self, numbers: &[usize]) {
        self.set_numbers(numbers, |contents| &mut contents.partitions);
    }

    pub fn set_zones(&self, numbers: &[usize]) {
        self.set_numbers(numbers, |contents| &mut contents.zones);
    }

    /// Records what the panel calls a partition, and says whether that told
    /// the store anything it did not have.
    pub fn set_partition_label(&self, number: usize, label: String) -> bool {
        self.set_label(number, label, |contents| &mut contents.partitions)
    }

    /// Records what the panel calls a zone, and says whether that told the
    /// store anything it did not have.
    pub fn set_zone_label(&self, number: usize, label: String) -> bool {
        self.set_label(number, label, |contents| &mut contents.zones)
    }

    pub fn set_partition_status(&self, number: usize, status: StatusWord) {
        self.set_status(number, status, |contents| &mut contents.partitions);
    }

    pub fn set_zone_status(&self, number: usize, status: StatusWord) {
        self.set_status(number, status, |contents| &mut contents.zones);
    }

    /// Forgets where everything stands, which is what losing the panel
    /// means.
    ///
    /// What the panel calls things stays. That is configuration rather than
    /// state, and it changes about once a decade, so a reconnect has only
    /// what was never read to ask about.
    pub fn disconnect(&self) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");
            let contents = &mut *contents;

            let settled = !contents.connected
                && contents
                    .partitions
                    .values()
                    .chain(contents.zones.values())
                    .all(|entry| entry.status.is_none());

            if settled {
                return;
            }

            contents.connected = false;

            for entry in contents
                .partitions
                .values_mut()
                .chain(contents.zones.values_mut())
            {
                entry.status = None;
            }
        }

        self.wake();
    }

    fn without_label(&self, pick: impl Fn(&Contents) -> &HashMap<usize, Entry>) -> Vec<usize> {
        let contents = self.contents.lock().expect("the store is poisoned");

        let mut numbers: Vec<usize> = pick(&contents)
            .iter()
            .filter(|(_, entry)| entry.label == Label::Unread)
            .map(|(number, _)| *number)
            .collect();

        numbers.sort_unstable();

        numbers
    }

    fn set_numbers(
        &self,
        numbers: &[usize],
        pick: impl Fn(&mut Contents) -> &mut HashMap<usize, Entry>,
    ) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");
            let entries = pick(&mut contents);

            let known: Vec<usize> = entries.keys().copied().collect();
            if known.len() == numbers.len() && numbers.iter().all(|n| entries.contains_key(n)) {
                return;
            }

            entries.retain(|number, _| numbers.contains(number));

            for number in numbers {
                entries.entry(*number).or_default();
            }
        }

        self.wake();
    }

    fn set_label(
        &self,
        number: usize,
        label: String,
        pick: impl Fn(&mut Contents) -> &mut HashMap<usize, Entry>,
    ) -> bool {
        // Blank is an answer rather than a failure: the entry has no name,
        // and asking again will not give it one.
        let label = if label.is_empty() {
            Label::Unnamed
        } else {
            Label::Named(label)
        };

        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            let Some(entry) = pick(&mut contents).get_mut(&number) else {
                return false;
            };

            if entry.label == label {
                return false;
            }

            entry.label = label;
        }

        self.wake();

        true
    }

    fn set_status(
        &self,
        number: usize,
        status: StatusWord,
        pick: impl Fn(&mut Contents) -> &mut HashMap<usize, Entry>,
    ) {
        {
            let mut contents = self.contents.lock().expect("the store is poisoned");

            let Some(entry) = pick(&mut contents).get_mut(&number) else {
                return;
            };

            if entry.status.as_ref() == Some(&status) {
                return;
            }

            entry.status = Some(status);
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

    use super::*;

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

    /// A partition reporting armed and away.
    fn armed() -> StatusWord {
        let data = [0x02, 0x01, 0x00, 0x03, 0x05, 0x00, 0x00];
        let mut reader = crate::itv2::Reader::new(&data);

        crate::itv2::PartitionStatus::read(&mut reader)
            .unwrap()
            .statuses[0]
            .clone()
    }

    #[test]
    fn answers_by_the_label_the_panel_gave() {
        let store = Store::default();

        store.set_partitions(&[1]);
        store.set_partition_label(1, String::from("Maison"));
        store.set_partition_status(1, armed());

        assert!(store.partition_flag("Maison", PartitionFlag::Armed));
        assert!(store.partition_flag("Maison", PartitionFlag::Away));
        assert!(!store.partition_flag("Maison", PartitionFlag::Stay));
    }

    #[test]
    fn says_nothing_is_set_for_a_label_it_does_not_have() {
        let store = Store::default();

        assert!(!store.partition_flag("Nowhere", PartitionFlag::Armed));
        assert!(!store.zone_flag("Nowhere", ZoneFlag::Open));
    }

    #[test]
    fn says_nothing_is_set_before_a_status_arrives() {
        let store = Store::default();

        store.set_partitions(&[1]);
        store.set_partition_label(1, String::from("Maison"));

        assert!(!store.partition_flag("Maison", PartitionFlag::Armed));
    }

    #[test]
    fn keeps_what_it_knows_when_the_same_partitions_are_reported() {
        let store = Store::default();

        store.set_partitions(&[1]);
        store.set_partition_label(1, String::from("Maison"));
        store.set_partitions(&[1]);

        assert!(store.partitions_without_label().is_empty());
    }

    #[test]
    fn forgets_a_partition_the_panel_no_longer_reports() {
        let store = Store::default();

        store.set_partitions(&[1, 2]);
        store.set_partition_label(2, String::from("Garage"));
        store.set_partitions(&[1]);

        assert!(!store.partition_flag("Garage", PartitionFlag::Armed));
        assert_eq!(store.partition_numbers(), vec![1]);
    }

    #[test]
    fn lists_what_still_needs_a_label() {
        let store = Store::default();

        store.set_zones(&[1, 2, 3]);
        store.set_zone_label(2, String::from("Cuisine"));

        assert_eq!(store.zones_without_label(), vec![1, 3]);
    }

    #[test]
    fn ignores_a_label_for_something_it_does_not_have() {
        let store = Store::default();

        assert!(!store.set_partition_label(9, String::from("Nowhere")));
        assert!(store.partition_numbers().is_empty());
    }

    #[test]
    fn says_whether_a_label_told_it_anything() {
        let store = Store::default();

        store.set_zones(&[1]);

        assert!(store.set_zone_label(1, String::from("Cuisine")));
        assert!(!store.set_zone_label(1, String::from("Cuisine")));
    }

    #[test]
    fn wakes_a_subscriber_when_something_changes() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        store.subscribe(notify);

        store.set_connected(true);
        assert_eq!(wakes.load(Ordering::Relaxed), 1);

        store.set_partitions(&[1]);
        assert_eq!(wakes.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn stays_quiet_when_nothing_changed() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        store.subscribe(notify);

        store.set_connected(true);
        store.set_connected(true);

        store.set_partitions(&[1]);
        store.set_partitions(&[1]);

        store.set_partition_label(1, String::from("Maison"));
        store.set_partition_label(1, String::from("Maison"));

        assert_eq!(wakes.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn stops_waking_a_subscriber_that_withdrew() {
        let store = Store::default();
        let (notify, wakes) = counting_notify();

        let subscription = store.subscribe(notify);
        store.unsubscribe(subscription);

        store.set_connected(true);

        assert_eq!(wakes.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn forgets_where_things_stand_once_the_panel_goes() {
        let store = Store::default();

        store.set_connected(true);
        store.set_partitions(&[1]);
        store.set_partition_label(1, String::from("Maison"));
        store.set_partition_status(1, armed());

        store.disconnect();

        assert!(!store.connected());
        assert!(!store.partition_flag("Maison", PartitionFlag::Armed));
    }

    #[test]
    fn keeps_what_the_panel_calls_things_once_it_goes() {
        let store = Store::default();

        store.set_connected(true);
        store.set_zones(&[1, 2]);
        store.set_zone_label(1, String::from("Cuisine"));

        store.disconnect();

        // Only the one never read is worth asking about again.
        assert_eq!(store.zones_without_label(), vec![2]);
    }

    #[test]
    fn takes_a_blank_label_for_an_answer() {
        let store = Store::default();

        store.set_zones(&[1, 2]);
        store.set_zone_label(1, String::new());

        assert_eq!(store.zones_without_label(), vec![2]);
    }

    #[test]
    fn answers_to_no_name_at_all() {
        let store = Store::default();

        store.set_partitions(&[1]);
        store.set_partition_label(1, String::new());
        store.set_partition_status(1, armed());

        assert!(!store.partition_flag("", PartitionFlag::Armed));
    }
}
