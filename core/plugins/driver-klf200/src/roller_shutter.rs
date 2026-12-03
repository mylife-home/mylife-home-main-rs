use std::convert::Infallible;
use std::sync::Arc;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::{Command, Device, Store, Subscription, stores};

#[derive(MylifePlugin, Debug)]
#[mylife_plugin(description = "Volet roulant Somfy", usage = "actuator")]
pub struct RollerShutter {
    #[mylife_config(
        description = "Identifiant de la box KLF200 à partir de laquelle se connecter"
    )]
    box_key: String,

    #[mylife_config(description = "Nom saisi pour le périphérique sur la box KLF200")]
    device_name: String,

    #[mylife_state]
    online: State<bool>,

    #[mylife_state]
    exec: State<bool>,

    #[mylife_state(r#type = "range[0;100]")]
    value: State<i64>,

    waker: WakeHandle,
    store: Option<Arc<Store>>,
    subscription: Option<Subscription>,
    device: Option<Device>,
}

impl MylifePluginHooks for RollerShutter {
    type Error = Infallible;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            box_key: String::new(),
            device_name: String::new(),
            online: State::default(),
            exec: State::default(),
            value: State::default(),
            waker,
            store: None,
            subscription: None,
            device: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let store = stores::acquire(&self.box_key);

        self.subscription = Some(store.subscribe(Box::new({
            let waker = self.waker.clone();
            move || waker.wake()
        })));
        self.store = Some(store);

        Ok(())
    }

    /// Reads the store rather than replaying what changed, so a wake that
    /// arrives late still leaves the component showing what is true now.
    fn async_handler(&mut self) {
        let Some(store) = self.store.clone() else {
            return;
        };

        self.device = store.device(&self.device_name);

        // A shutter is only usable once its box is connected and the gateway
        // has reported the device it names.
        let device = self.device.clone();
        let online = store.online() && device.is_some();

        if *self.online.get() != online {
            self.online.set(online);
        }

        let Some(device) = device.filter(|_| online) else {
            if *self.exec.get() {
                self.exec.set(false);
            }

            return;
        };

        let executing = store.executing(device.index);
        if *self.exec.get() != executing {
            self.exec.set(executing);
        }

        if let Some(state) = store.state(device.index) {
            let position = i64::from(state.position);

            if *self.value.get() != position {
                self.value.set(position);
            }
        }
    }
}

#[mylife_actions]
impl RollerShutter {
    #[mylife_action]
    fn do_open(&mut self, arg: bool) {
        if arg {
            self.execute(Command::SetPosition {
                node: 0,
                position: 100,
            });
        }
    }

    #[mylife_action]
    fn do_close(&mut self, arg: bool) {
        if arg {
            self.execute(Command::SetPosition {
                node: 0,
                position: 0,
            });
        }
    }

    #[mylife_action]
    fn toggle(&mut self, arg: bool) {
        if arg {
            self.execute(Command::Mode { node: 0 });
        }
    }

    #[mylife_action(r#type = "range[-1;100]")]
    fn set_value(&mut self, arg: i64) {
        // Minus one is how a binding says it has nothing to ask for.
        if arg < 0 {
            return;
        }

        self.execute(Command::SetPosition {
            node: 0,
            position: arg.clamp(0, 100) as u8,
        });
    }

    #[mylife_action]
    fn interrupt(&mut self, arg: bool) {
        if arg {
            self.execute(Command::Stop { node: 0 });
        }
    }
}

impl RollerShutter {
    /// Posts a command against this component's device.
    ///
    /// The node the caller passes is ignored: a component acts on the device
    /// it is configured for, and nothing else.
    fn execute(&self, command: Command) {
        if !*self.online.get() {
            return;
        }

        let (Some(store), Some(device)) = (&self.store, &self.device) else {
            return;
        };

        let command = match command {
            Command::SetPosition { position, .. } => Command::SetPosition {
                node: device.index,
                position,
            },
            Command::Stop { .. } => Command::Stop { node: device.index },
            Command::Mode { .. } => Command::Mode { node: device.index },
            Command::Reboot => Command::Reboot,
        };

        store.execute(command);
    }
}

impl Drop for RollerShutter {
    fn drop(&mut self) {
        let Some(store) = self.store.take() else {
            return;
        };

        if let Some(subscription) = self.subscription.take() {
            store.unsubscribe(subscription);
        }

        drop(store);
        stores::release(&self.box_key);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::stores::tests::is_held;

    const PLUGIN: &str = "driver-klf200.roller-shutter";

    #[tokio::test]
    async fn it_holds_its_store_for_as_long_as_it_runs() {
        let env = TestEnv::new().await;

        assert!(!is_held("shutter-test-held"));

        let component = env
            .component(PLUGIN)
            .config("boxKey", "shutter-test-held")
            .config("deviceName", "bed")
            .start()
            .await;

        assert!(is_held("shutter-test-held"));

        component.terminate().await;
        env.terminate().await;

        assert!(!is_held("shutter-test-held"));
    }

    #[tokio::test]
    async fn it_is_offline_until_its_box_reports_its_device() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("boxKey", "shutter-test-offline")
            .config("deviceName", "bed")
            .start()
            .await;

        assert_eq!(component.state("online").await, Value::Bool(false));
        assert_eq!(component.state("exec").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn its_actions_do_nothing_while_it_is_offline() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("boxKey", "shutter-test-actions")
            .config("deviceName", "bed")
            .start()
            .await;

        // There is no device to act on, so each of these is a no-op rather
        // than a panic or a command posted against node zero.
        component.action("doOpen", Value::Bool(true));
        component.action("doClose", Value::Bool(true));
        component.action("toggle", Value::Bool(true));
        component.action("interrupt", Value::Bool(true));
        component.action("setValue", Value::Range(50));
        component.action("setValue", Value::Range(-1));

        assert_eq!(component.state("online").await, Value::Bool(false));

        component.terminate().await;
        env.terminate().await;
    }
}
