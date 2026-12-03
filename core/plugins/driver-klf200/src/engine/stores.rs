//! The stores this module has running, by the key their config gives them.
//!
//! A box component and the shutter components that read it name the same key
//! rather than holding each other, so the only thing between them is the
//! store this hands out. The module name is part of what a call means, so a
//! plugin writes `stores::acquire` rather than `engine::acquire`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use super::store::Store;

/// A store and the number of components still interested in it.
struct Held {
    store: Arc<Store>,
    users: usize,
}

fn stores() -> &'static Mutex<HashMap<String, Held>> {
    static STORES: OnceLock<Mutex<HashMap<String, Held>>> = OnceLock::new();

    STORES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The store for this key, created if this is the first component to ask.
pub fn acquire(key: &str) -> Arc<Store> {
    let mut stores = stores().lock().expect("the stores are poisoned");

    let held = stores.entry(key.to_owned()).or_insert_with(|| {
        tracing::debug!(box_key = key, "opening a store");

        Held {
            store: Arc::new(Store::default()),
            users: 0,
        }
    });

    held.users += 1;

    held.store.clone()
}

/// Gives a store back. The last component to do so takes it away.
pub fn release(key: &str) {
    let mut stores = stores().lock().expect("the stores are poisoned");

    let Some(held) = stores.get_mut(key) else {
        tracing::warn!(box_key = key, "released a store that was not held");
        return;
    };

    held.users -= 1;

    if held.users == 0 {
        tracing::debug!(box_key = key, "closing a store");
        stores.remove(key);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Whether a store is held for this key, which is how a plugin test sees
    /// what its component took and gave back.
    pub fn is_held(key: &str) -> bool {
        stores()
            .lock()
            .expect("the stores are poisoned")
            .contains_key(key)
    }

    #[test]
    fn hands_the_same_store_to_everyone_naming_the_key() {
        let first = acquire("stores-test-shared");
        let second = acquire("stores-test-shared");

        assert!(Arc::ptr_eq(&first, &second));

        release("stores-test-shared");
        release("stores-test-shared");
    }

    #[test]
    fn keeps_a_store_until_the_last_component_gives_it_back() {
        assert!(!is_held("stores-test-counted"));

        let _first = acquire("stores-test-counted");
        let _second = acquire("stores-test-counted");
        assert!(is_held("stores-test-counted"));

        release("stores-test-counted");
        assert!(is_held("stores-test-counted"));

        release("stores-test-counted");
        assert!(!is_held("stores-test-counted"));
    }

    #[test]
    fn lets_a_key_it_does_not_hold_be_released() {
        release("stores-test-unknown");
    }
}
