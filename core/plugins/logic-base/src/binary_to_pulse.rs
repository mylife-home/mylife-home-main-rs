use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Émet une impulsion sur on à chaque vrai reçu, sur off à chaque faux reçu",
    usage = "logic"
)]
pub struct BinaryToPulse {
    #[mylife_state]
    off: State<bool>,

    #[mylife_state]
    on: State<bool>,
}

impl MylifePluginHooks for BinaryToPulse {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }
}

#[mylife_actions]
impl BinaryToPulse {
    #[mylife_action]
    fn action(&mut self, arg: bool) {
        if arg {
            self.on.set(true);
            self.on.set(false);
        } else {
            self.off.set(true);
            self.off.set(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.binary-to-pulse";

    const PULSE: [Value; 3] = [Value::Bool(false), Value::Bool(true), Value::Bool(false)];

    #[tokio::test]
    async fn a_true_pulses_the_on_state() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("action", Value::Bool(true));

        component.wait_changes("on", &PULSE).await;
        assert_eq!(component.changes("off"), vec![Value::Bool(false)]);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_false_pulses_the_off_state() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        component.action("action", Value::Bool(false));

        component.wait_changes("off", &PULSE).await;
        assert_eq!(component.changes("on"), vec![Value::Bool(false)]);

        component.terminate().await;
        env.terminate().await;
    }
}
