use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::sky::Place;

/// Told when the place changes. A component passes one that wakes it.
pub type Notify = Box<dyn Fn() + Send + Sync>;

/// Identifies a component's interest in the store, so it can be withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subscription(u64);

/// Where a key stands, and who wants to know.
///
/// A location component claims the store with its coordinates. Event and
/// daylight components read them and are woken when they come or go, so a
/// reader that starts before its location simply waits for it.
#[derive(Default)]
pub struct Store {
    place: Mutex<Option<Place>>,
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
            .field("place", &self.place)
            .field("subscribers", &subscribers)
            .finish_non_exhaustive()
    }
}

impl Store {
    /// Asks to be told whenever the place changes.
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

    /// Where the key stands, once a location has said so.
    pub fn place(&self) -> Option<Place> {
        *self.place.lock().expect("the store is poisoned")
    }

    /// Settles where the key stands. Refused when another location holds it,
    /// since readers could not tell which of the two they follow.
    pub fn claim(&self, place: Place) -> bool {
        {
            let mut held = self.place.lock().expect("the store is poisoned");

            if held.is_some() {
                return false;
            }

            *held = Some(place);
        }

        self.wake();
        true
    }

    /// Withdraws the place, leaving the readers waiting for another.
    pub fn vacate(&self) {
        self.place.lock().expect("the store is poisoned").take();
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
    use std::sync::atomic::AtomicUsize;

    use super::*;

    fn place() -> Place {
        Place::new(48.86, 2.35).unwrap()
    }

    #[test]
    fn a_key_holds_one_place_until_it_is_vacated() {
        let store = Store::default();

        assert!(store.claim(place()));
        assert!(!store.claim(Place::new(45.0, 5.0).unwrap()));
        assert_eq!(store.place(), Some(place()));

        store.vacate();
        assert_eq!(store.place(), None);
        assert!(store.claim(Place::new(45.0, 5.0).unwrap()));
    }

    #[test]
    fn readers_are_woken_when_the_place_comes_and_goes() {
        let store = Store::default();
        let woken = Arc::new(AtomicUsize::new(0));

        let subscription = store.subscribe(Box::new({
            let woken = woken.clone();
            move || {
                woken.fetch_add(1, Ordering::Relaxed);
            }
        }));

        store.claim(place());
        store.vacate();
        assert_eq!(woken.load(Ordering::Relaxed), 2);

        store.unsubscribe(subscription);
        store.claim(place());
        assert_eq!(woken.load(Ordering::Relaxed), 2);
    }
}
