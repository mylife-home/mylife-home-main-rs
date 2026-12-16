use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit une consigne de température entière en décimal",
    usage = "logic"
)]
pub struct TemperatureToFloat {
    #[mylife_state]
    value: State<f64>,
}

impl MylifePluginHooks for TemperatureToFloat {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl TemperatureToFloat {
    #[mylife_action(r#type = "range[17;30]")]
    fn set_value(&mut self, arg: i64) {
        self.value.set(arg as f64);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.temperature-to-float";

    #[tokio::test]
    async fn it_widens_the_temperature_to_a_float() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(component.state("value").await, Value::Float(0.0));

        component.action("setValue", Value::Range(21));
        component.wait_state("value", Value::Float(21.0)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
