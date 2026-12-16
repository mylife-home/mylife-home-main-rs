use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Pourcentage exposé à l'interface utilisateur, -1 pour aucune valeur",
    usage = "ui"
)]
pub struct UiStateNullablePercent {
    #[mylife_state(r#type = "range[-1;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for UiStateNullablePercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl UiStateNullablePercent {
    #[mylife_action(r#type = "range[-1;100]")]
    fn set_value(&mut self, arg: i64) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "ui-base.ui-state-nullable-percent";

    #[tokio::test]
    async fn it_holds_what_it_is_set_to() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("setValue", Value::Range(75));
        component.wait_state("value", Value::Range(75)).await;

        // -1 is the null of this range, and passes through like any other value.
        component.action("setValue", Value::Range(-1));
        component.wait_state("value", Value::Range(-1)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
