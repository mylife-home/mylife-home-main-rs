use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Pourcentage constant, fixé par la configuration",
    usage = "logic"
)]
pub struct ConstantPercent {
    #[mylife_config(name = "value")]
    config_value: i64,

    #[mylife_state(r#type = "range[0;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for ConstantPercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let value = self.config_value.clamp(0, 100);
        self.value.set(value);
        Ok(())
    }
}

#[mylife_actions]
impl ConstantPercent {}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.constant-percent";

    #[tokio::test]
    async fn it_publishes_its_configured_value() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("value", 42).start().await;

        assert_eq!(component.state("value").await, Value::Range(42));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_value_outside_the_percent_range_is_clamped() {
        let env = TestEnv::new().await;

        let above = env.component(PLUGIN).config("value", 300).start().await;
        assert_eq!(above.state("value").await, Value::Range(100));
        above.terminate().await;

        let below = env.component(PLUGIN).config("value", -5).start().await;
        assert_eq!(below.state("value").await, Value::Range(0));
        below.terminate().await;

        env.terminate().await;
    }
}
