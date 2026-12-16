use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Télérupteur : chaque impulsion inverse l'état, on et off le forcent",
    usage = "logic"
)]
pub struct StepRelay {
    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for StepRelay {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl StepRelay {
    #[mylife_action]
    fn action(&mut self, arg: bool) {
        if arg {
            self.value.set(!self.value.get());
        }
    }

    #[mylife_action]
    fn on(&mut self, arg: bool) {
        if arg {
            self.value.set(true);
        }
    }

    #[mylife_action]
    fn off(&mut self, arg: bool) {
        if arg {
            self.value.set(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.step-relay";

    #[tokio::test]
    async fn only_a_true_toggles_it() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("action", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        // The release of a push button, which must not toggle back.
        component.action("action", Value::Bool(false));

        component.action("action", Value::Bool(true));
        component.wait_state("value", Value::Bool(false)).await;

        assert_eq!(
            component.changes("value"),
            vec![Value::Bool(false), Value::Bool(true), Value::Bool(false)]
        );

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn on_and_off_force_the_value() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("on", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("on", Value::Bool(false));
        component.action("off", Value::Bool(false));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("off", Value::Bool(true));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
