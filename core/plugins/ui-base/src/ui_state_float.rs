use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Décimal exposé à l'interface utilisateur", usage = "ui")]
pub struct UiStateFloat {
    #[mylife_state]
    value: State<f64>,
}

impl MylifePluginHooks for UiStateFloat {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl UiStateFloat {
    #[mylife_action]
    fn set_value(&mut self, arg: f64) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "ui-base.ui-state-float";

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setValue", Value::Float(-2.5));
        component.wait_state("value", Value::Float(-2.5)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
