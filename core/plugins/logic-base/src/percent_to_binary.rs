use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Vrai quand le pourcentage atteint le seuil configuré",
    usage = "logic"
)]
pub struct PercentToBinary {
    #[mylife_config]
    threshold: i64,

    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for PercentToBinary {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl PercentToBinary {
    #[mylife_action(r#type = "range[0;100]")]
    fn set_value(&mut self, arg: i64) {
        self.value.set(arg >= self.threshold);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.percent-to-binary";

    #[tokio::test]
    async fn it_holds_from_its_threshold_up() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("threshold", 50).start().await;

        component.action("setValue", Value::Range(49));
        component.wait_state("value", Value::Bool(false)).await;

        component.action("setValue", Value::Range(50));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("setValue", Value::Range(100));
        component.wait_state("value", Value::Bool(true)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
