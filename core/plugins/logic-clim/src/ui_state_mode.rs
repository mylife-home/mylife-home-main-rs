use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Mode de climatisation exposé à l'interface utilisateur",
    usage = "ui"
)]
pub struct UiStateMode {
    #[mylife_state(r#type = "enum{cool,dry,fan-only,heat,heat-cool,off}")]
    value: State<String>,
}

impl MylifePluginHooks for UiStateMode {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.value.set(String::from("off"));
        Ok(())
    }
}

#[mylife_actions]
impl UiStateMode {
    #[mylife_action(r#type = "enum{cool,dry,fan-only,heat,heat-cool,off}")]
    fn set_value(&mut self, arg: String) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.ui-state-mode";

    #[tokio::test]
    async fn it_starts_off_and_holds_what_it_is_given() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(
            component.state("value").await,
            Value::Enum(String::from("off"))
        );

        component.action("setValue", Value::Enum(String::from("heat-cool")));
        component
            .wait_state("value", Value::Enum(String::from("heat-cool")))
            .await;

        component.terminate().await;
        env.terminate().await;
    }
}
