use std::convert::Infallible;
use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::{self, Command, Store, Subscription, stores};

/// The connection to one KLF 200.
///
/// Named `KlfBox` rather than `Box`, which is a reserved word and would
/// shadow the standard one. The published name is unchanged.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    name = "box",
    description = "Connexion à une box Velux KLF 200",
    usage = "actuator"
)]
pub struct KlfBox {
    #[mylife_config(
        description = "Identifiant pour que les composants soient mises à jour à partir de cette box KLF200"
    )]
    box_key: String,

    #[mylife_config(description = "Format : 'IP/hostname:port'")]
    address: String,

    #[mylife_config]
    password: String,

    #[mylife_state]
    online: State<bool>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
}

impl MylifePluginHooks for KlfBox {
    type Error = Infallible;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            box_key: String::new(),
            address: String::new(),
            password: String::new(),
            online: State::default(),
            waker,
            store: None,
            subscription: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let store = stores::acquire(&self.box_key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));

        engine::start(store.clone(), self.address.clone(), self.password.clone());

        self.store = Some(store);

        Ok(())
    }

    fn async_handler(&mut self) {
        let Some(online) = self.store.as_ref().map(|store| store.online()) else {
            return;
        };

        if *self.online.get() != online {
            self.online.set(online);
        }
    }
}

#[mylife_actions]
impl KlfBox {
    #[mylife_action]
    fn reboot(&mut self, arg: bool) {
        if !arg {
            return;
        }

        if let Some(store) = &self.store {
            store.execute(Command::Reboot);
        }
    }
}

impl Drop for KlfBox {
    fn drop(&mut self) {
        let Some(store) = self.store.take() else {
            return;
        };

        if let Some(subscription) = self.subscription.take() {
            store.unsubscribe(subscription);
        }

        // Taking the task away is what stops it, and what closes the
        // connection: a gateway only has two and reclaims one when it is
        // closed, section 4.1.
        store.detach();

        drop(store);
        stores::release(&self.box_key);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "driver-klf200.box";

    /// Refuses every connection, so the box never comes online.
    const UNREACHABLE: &str = "127.0.0.1:1";

    #[tokio::test]
    async fn it_holds_its_store_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;

        assert!(!is_held("box-test-held"));

        let component = env
            .component(PLUGIN)
            .config("boxKey", "box-test-held")
            .config("address", UNREACHABLE)
            .config("password", "secret")
            .start()
            .await;

        assert!(is_held("box-test-held"));

        component.terminate().await;
        env.terminate().await;

        assert!(!is_held("box-test-held"));
    }

    #[tokio::test]
    async fn it_stays_offline_without_a_gateway() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("boxKey", "box-test-offline")
            .config("address", UNREACHABLE)
            .config("password", "secret")
            .start()
            .await;

        assert_eq!(component.state("online").await, Value::Bool(false));

        // Nothing to reboot, so this reaches the task and is dropped there.
        component.action("reboot", Value::Bool(true));

        component.terminate().await;
        env.terminate().await;
    }
}
