use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Inverse un booléen", usage = "logic")]
pub struct BoolNot {
    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for BoolNot {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl BoolNot {
    #[mylife_action]
    fn set(&mut self, arg: bool) {
        self.value.set(!arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.bool-not";

    #[tokio::test]
    async fn it_inverts_its_input() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("set", Value::Bool(false));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("set", Value::Bool(true));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
