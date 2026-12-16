use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(description = "Texte exposé à l'interface utilisateur", usage = "ui")]
pub struct UiStateText {
    #[mylife_state]
    value: State<String>,
}

impl MylifePluginHooks for UiStateText {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl UiStateText {
    #[mylife_action]
    fn set_value(&mut self, arg: String) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "ui-base.ui-state-text";

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(component.state("value").await, Value::Text(String::new()));

        component.action("setValue", Value::Text(String::from("salon")));
        component
            .wait_state("value", Value::Text(String::from("salon")))
            .await;

        component.terminate().await;
        env.terminate().await;
    }
}
