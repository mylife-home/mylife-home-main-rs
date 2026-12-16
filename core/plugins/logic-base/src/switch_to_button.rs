use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Transforme un interrupteur en bouton : une impulsion à chaque changement de position",
    usage = "logic"
)]
pub struct SwitchToButton {
    switch_: bool,

    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for SwitchToButton {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl SwitchToButton {
    #[mylife_action]
    fn action(&mut self, arg: bool) {
        if self.switch_ == arg {
            return;
        }

        self.switch_ = arg;
        self.value.set(true);
        self.value.set(false);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.switch-to-button";

    #[tokio::test]
    async fn every_change_of_the_switch_pulses_the_button() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("action", Value::Bool(true));
        component
            .wait_changes(
                "value",
                &[Value::Bool(false), Value::Bool(true), Value::Bool(false)],
            )
            .await;

        component.action("action", Value::Bool(false));
        component
            .wait_changes(
                "value",
                &[
                    Value::Bool(false),
                    Value::Bool(true),
                    Value::Bool(false),
                    Value::Bool(true),
                    Value::Bool(false),
                ],
            )
            .await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn the_switch_staying_put_pulses_nothing() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        // The switch starts false, so a false leaves it where it is.
        component.action("action", Value::Bool(false));
        component.action("action", Value::Bool(false));

        component.action("action", Value::Bool(true));
        component
            .wait_changes(
                "value",
                &[Value::Bool(false), Value::Bool(true), Value::Bool(false)],
            )
            .await;

        component.terminate().await;
        env.terminate().await;
    }
}
