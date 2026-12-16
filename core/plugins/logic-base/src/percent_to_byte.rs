use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit un pourcentage en octet (0 à 255)",
    usage = "logic"
)]
pub struct PercentToByte {
    #[mylife_state(r#type = "range[0;255]")]
    value: State<i64>,
}

impl MylifePluginHooks for PercentToByte {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl PercentToByte {
    #[mylife_action(r#type = "range[0;100]")]
    fn set_value(&mut self, arg: i64) {
        self.value.set(arg * 255 / 100);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.percent-to-byte";

    #[tokio::test]
    async fn it_scales_a_percent_onto_the_byte_range() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setValue", Value::Range(100));
        component.wait_state("value", Value::Range(255)).await;

        component.action("setValue", Value::Range(0));
        component.wait_state("value", Value::Range(0)).await;

        // 50 * 255 / 100 is 127.5, and integer division keeps 127.
        component.action("setValue", Value::Range(50));
        component.wait_state("value", Value::Range(127)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
