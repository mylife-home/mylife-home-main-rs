use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Mémorise un décimal", usage = "logic")]
pub struct ValueFloat {
    #[mylife_state]
    value: State<f64>,
}

impl MylifePluginHooks for ValueFloat {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.value.set(f64::NAN);
        Ok(())
    }
}

#[mylife_actions]
impl ValueFloat {
    #[mylife_action]
    fn set_value(&mut self, arg: f64) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.value-float";

    #[tokio::test]
    async fn it_starts_nan() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        let value = component.state("value").await;
        assert!(value.as_float().is_some_and(f64::is_nan), "got {value:?}");

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setValue", Value::Float(1.5));
        component.wait_state("value", Value::Float(1.5)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
