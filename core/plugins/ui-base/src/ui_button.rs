use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Bouton de l'interface utilisateur", usage = "ui")]
pub struct UiButton {
    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for UiButton {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl UiButton {
    #[mylife_action]
    fn action(&mut self, arg: bool) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "ui-base.ui-button";

    #[tokio::test]
    async fn the_state_follows_the_button() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(component.state("value").await, Value::Bool(false));

        // A button reports both edges, unlike the pulse plugins.
        component.action("action", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("action", Value::Bool(false));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
