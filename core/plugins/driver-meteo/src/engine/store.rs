use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::open_meteo::Report;

/// Told when the report may read differently. A component passes one that
/// wakes it.
pub type Notify = Box<dyn Fn() + Send + Sync>;

/// Identifies a component's interest in the store, so it can be withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subscription(u64);

#[derive(Debug, Default)]
struct Held {
    claimed: bool,
    report: Option<Arc<Report>>,
}

/// The weather a key stands in, and who wants to know.
///
/// A source component claims the store and publishes each report it fetches.
/// Readers are woken at each fetch, failed ones included, since a report
/// that is not replaced keeps aging and a balance has to notice it going
/// stale.
#[derive(Default)]
pub struct Store {
    held: Mutex<Held>,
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
            .field("held", &self.held)
            .field("subscribers", &subscribers)
            .finish_non_exhaustive()
    }
}

impl Store {
    /// Asks to be told whenever the report may read differently.
    pub fn subscribe(&self, notify: Notify) -> Subscription {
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

    /// The last report fetched, while a source holds the key.
    pub fn report(&self) -> Option<Arc<Report>> {
        self.held
            .lock()
            .expect("the store is poisoned")
            .report
            .clone()
    }

    /// Takes the key for a source. Refused when another source holds it,
    /// since readers could not tell which of the two they follow.
    pub fn claim(&self) -> bool {
        let mut held = self.held.lock().expect("the store is poisoned");

        if held.claimed {
            return false;
        }

        held.claimed = true;
        true
    }

    pub fn publish(&self, report: Arc<Report>) {
        self.held.lock().expect("the store is poisoned").report = Some(report);
        self.wake();
    }

    /// A fetch failed: the report stays, older.
    pub fn missed(&self) {
        self.wake();
    }

    /// Withdraws the source and its report.
    pub fn vacate(&self) {
        *self.held.lock().expect("the store is poisoned") = Held::default();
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
    use std::sync::atomic::AtomicUsize;

    use chrono::Utc;

    use super::*;
    use crate::open_meteo::Report;

    fn report() -> Arc<Report> {
        Arc::new(crate::open_meteo::tests::report(Utc::now(), &[]))
    }

    #[test]
    fn a_key_holds_one_source_until_it_is_vacated() {
        let store = Store::default();

        assert!(store.claim());
        assert!(!store.claim());

        store.publish(report());
        assert!(store.report().is_some());

        store.vacate();
        assert!(store.report().is_none());
        assert!(store.claim());
    }

    #[test]
    fn readers_are_woken_at_each_fetch_and_when_the_source_goes() {
        let store = Store::default();
        let woken = Arc::new(AtomicUsize::new(0));

        let subscription = store.subscribe(Box::new({
            let woken = woken.clone();
            move || {
                woken.fetch_add(1, Ordering::Relaxed);
            }
        }));

        store.claim();
        assert_eq!(woken.load(Ordering::Relaxed), 0);

        store.publish(report());
        store.missed();
        store.vacate();
        assert_eq!(woken.load(Ordering::Relaxed), 3);

        store.unsubscribe(subscription);
        store.missed();
        assert_eq!(woken.load(Ordering::Relaxed), 3);
    }
}
