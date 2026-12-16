use std::sync::Arc;

use core_plugin_runtime::WakeHandle;

use super::store::Subscription;
use super::{Store, stores};
use crate::open_meteo::Report;

/// A component's hold on the store its key names, waking it whenever the
/// report may read differently. Dropping it lets the store go.
#[derive(Debug)]
pub struct Reader {
    key: String,
    store: Arc<Store>,
    subscription: Subscription,
}

impl Reader {
    pub fn open(key: &str, waker: &WakeHandle) -> Self {
        let store = stores::acquire(key);

        let subscription = store.subscribe(Box::new({
            let waker = waker.clone();
            move || waker.wake()
        }));

        Self {
            key: key.to_owned(),
            store,
            subscription,
        }
    }

    pub fn report(&self) -> Option<Arc<Report>> {
        self.store.report()
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.store.unsubscribe(self.subscription);
        stores::release(&self.key);
    }
}
