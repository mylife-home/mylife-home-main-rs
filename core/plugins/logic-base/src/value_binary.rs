use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Mémorise un booléen", usage = "logic")]
pub struct ValueBinary {
    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for ValueBinary {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl ValueBinary {
    #[mylife_action]
    fn set_value(&mut self, arg: bool) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.value-binary";

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(component.state("value").await, Value::Bool(false));

        component.action("setValue", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("setValue", Value::Bool(false));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
