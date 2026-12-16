use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Booléen constant, fixé par la configuration",
    usage = "logic"
)]
pub struct ConstantBool {
    #[mylife_config(name = "value")]
    config_value: bool,

    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for ConstantBool {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.value.set(self.config_value);
        Ok(())
    }
}

#[mylife_actions]
impl ConstantBool {}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.constant-bool";

    #[tokio::test]
    async fn it_publishes_its_configured_value() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("value", true).start().await;

        assert_eq!(component.state("value").await, Value::Bool(true));

        component.terminate().await;
        env.terminate().await;
    }
}
