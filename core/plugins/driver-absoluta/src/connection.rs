use std::convert::Infallible;
use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::{self, Runner, Store, Subscription, stores};

/// The link to one alarm panel.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "connexion vers centrale d'alarme Bentel Absoluta",
    usage = "sensor"
)]
pub struct Connection {
    #[mylife_config(description = "Clé de partage avec les autres composants")]
    key: String,

    #[mylife_config(description = "Adresse IP ou nom DNS de la centrale")]
    server_address: String,

    #[mylife_config(description = "Identifiant unique de la centrale")]
    uid: String,

    #[mylife_config(description = "Code pin de connexion")]
    pin: String,

    #[mylife_state(description = "Indique si la connexion à la centrale est établie")]
    connected: State<bool>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
    runner: Option<Runner>,
}

impl MylifePluginHooks for Connection {
    type Error = Infallible;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            server_address: String::new(),
            uid: String::new(),
            pin: String::new(),
            connected: State::default(),
            waker,
            store: None,
            subscription: None,
            runner: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let store = stores::acquire(&self.key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));

        tracing::debug!(
            uid = self.uid,
            "the panel identifier is configured but not yet used"
        );

        self.runner = Some(engine::start(
            store.clone(),
            self.server_address.clone(),
            self.pin.clone(),
        ));

        self.store = Some(store);

        Ok(())
    }

    fn async_handler(&mut self) {
        let Some(connected) = self.store.as_ref().map(|store| store.connected()) else {
            return;
        };

        if *self.connected.get() != connected {
            self.connected.set(connected);
        }
    }
}

#[mylife_actions]
impl Connection {}

impl Drop for Connection {
    fn drop(&mut self) {
        // Dropping the runner closes the session, which matters because a
        // panel takes one client at a time.
        self.runner = None;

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

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "driver-absoluta.connection";

    /// Refuses every connection, so the panel never comes online.
    const UNREACHABLE: &str = "127.0.0.1:1";

    #[tokio::test]
    async fn it_holds_its_store_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;

        assert!(!is_held("absoluta-test-held"));

        let component = env
            .component(PLUGIN)
            .config("key", "absoluta-test-held")
            .config("serverAddress", UNREACHABLE)
            .config("uid", "some-uid")
            .config("pin", "1234")
            .start()
            .await;

        assert!(is_held("absoluta-test-held"));

        component.terminate().await;
        env.terminate().await;

        assert!(!is_held("absoluta-test-held"));
    }

    #[tokio::test]
    async fn it_stays_disconnected_without_a_panel() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("key", "absoluta-test-offline")
            .config("serverAddress", UNREACHABLE)
            .config("uid", "some-uid")
            .config("pin", "1234")
            .start()
            .await;

        assert_eq!(component.state("connected").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }
}
