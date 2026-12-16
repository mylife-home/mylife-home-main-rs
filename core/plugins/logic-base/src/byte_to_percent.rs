use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit un octet (0 à 255) en pourcentage",
    usage = "logic"
)]
pub struct ByteToPercent {
    #[mylife_state(r#type = "range[0;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for ByteToPercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl ByteToPercent {
    #[mylife_action(r#type = "range[0;255]")]
    fn set(&mut self, arg: i64) {
        self.value.set(arg * 100 / 255);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.byte-to-percent";

    #[tokio::test]
    async fn it_scales_a_byte_onto_the_percent_range() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("set", Value::Range(255));
        component.wait_state("value", Value::Range(100)).await;

        component.action("set", Value::Range(0));
        component.wait_state("value", Value::Range(0)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn the_scale_truncates_rather_than_rounds() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        // 127 * 100 / 255 is 49.8, and integer division keeps 49.
        component.action("set", Value::Range(127));
        component.wait_state("value", Value::Range(49)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
