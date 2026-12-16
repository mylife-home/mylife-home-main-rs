use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::InputManager;

#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Reconnaît des séquences d'appuis courts et longs sur un bouton, une sortie par séquence",
    usage = "logic"
)]
pub struct SmartInput {
    #[mylife_config(description = "Séquence pour déclencher l'action. Ex: \"l ss\" ou \"l|ss\"")]
    triggers0: String,

    #[mylife_config(description = "Séquence pour déclencher l'action. Ex: \"l ss\" ou \"l|ss\"")]
    triggers1: String,

    #[mylife_config(description = "Séquence pour déclencher l'action. Ex: \"l ss\" ou \"l|ss\"")]
    triggers2: String,

    #[mylife_config(description = "Séquence pour déclencher l'action. Ex: \"l ss\" ou \"l|ss\"")]
    triggers3: String,

    #[mylife_state]
    output0: State<bool>,

    #[mylife_state]
    output1: State<bool>,

    #[mylife_state]
    output2: State<bool>,

    #[mylife_state]
    output3: State<bool>,

    manager: InputManager,
}

impl MylifePluginHooks for SmartInput {
    type Error = Infallible;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            triggers0: String::new(),
            triggers1: String::new(),
            triggers2: String::new(),
            triggers3: String::new(),
            output0: Default::default(),
            output1: Default::default(),
            output2: Default::default(),
            output3: Default::default(),
            manager: InputManager::new(waker),
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let triggers = [
            self.triggers0.clone(),
            self.triggers1.clone(),
            self.triggers2.clone(),
            self.triggers3.clone(),
        ];

        for (output, input) in triggers.iter().enumerate() {
            self.manager.add_triggers(input, output);
        }

        Ok(())
    }

    fn async_handler(&mut self) {
        if let Some(output) = self.manager.take_finished() {
            self.pulse(output);
        }
    }
}

#[mylife_actions]
impl SmartInput {
    #[mylife_action]
    fn action(&mut self, arg: bool) {
        if arg {
            self.manager.down();
        } else {
            self.manager.up();
        }
    }
}

impl SmartInput {
    fn pulse(&mut self, output: usize) {
        let state = match output {
            0 => &mut self.output0,
            1 => &mut self.output1,
            2 => &mut self.output2,
            3 => &mut self.output3,
            _ => return,
        };

        state.set(true);
        state.set(false);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use core_component_host::testing::{Component, TestEnv};
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-selectors.smart-input";

    const PULSE: [Value; 3] = [Value::Bool(false), Value::Bool(true), Value::Bool(false)];
    const QUIET: [Value; 1] = [Value::Bool(false)];

    /// A component whose four outputs cover a short press, a long one, a
    /// double press, and a pair of spellings of the same sequence.
    async fn component(env: &TestEnv) -> Component {
        env.component(PLUGIN)
            .config("triggers0", "s")
            .config("triggers1", "l")
            .config("triggers2", "ss")
            .config("triggers3", "sl|ls")
            .start()
            .await
    }

    async fn press(component: &Component, held: Duration) {
        component.action("action", Value::Bool(true));
        tokio::time::sleep(held).await;
        component.action("action", Value::Bool(false));
    }

    #[tokio::test(start_paused = true)]
    async fn a_short_press_pulses_its_output() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        press(&component, Duration::from_millis(100)).await;

        component.wait_changes("output0", &PULSE).await;
        assert_eq!(component.changes("output1"), QUIET);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_held_press_pulses_its_own_output() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        press(&component, Duration::from_millis(600)).await;

        component.wait_changes("output1", &PULSE).await;
        assert_eq!(component.changes("output0"), QUIET);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn two_short_presses_inside_the_gap_are_one_sequence() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        press(&component, Duration::from_millis(100)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        press(&component, Duration::from_millis(100)).await;

        component.wait_changes("output2", &PULSE).await;
        assert_eq!(component.changes("output0"), QUIET);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_gap_longer_than_the_wait_ends_the_sequence() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        press(&component, Duration::from_millis(100)).await;
        component.wait_changes("output0", &PULSE).await;

        press(&component, Duration::from_millis(100)).await;
        component
            .wait_changes("output0", &[PULSE.as_slice(), &PULSE[1..]].concat())
            .await;

        assert_eq!(component.changes("output2"), QUIET);

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn either_spelling_of_a_trigger_list_counts() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        press(&component, Duration::from_millis(600)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        press(&component, Duration::from_millis(100)).await;

        component.wait_changes("output3", &PULSE).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_sequence_no_output_claims_pulses_nothing() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        for _ in 0..3 {
            press(&component, Duration::from_millis(100)).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        tokio::time::sleep(Duration::from_millis(500)).await;

        for output in ["output0", "output1", "output2", "output3"] {
            assert_eq!(component.changes(output), QUIET, "{output} pulsed");
        }

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_release_with_no_press_behind_it_pulses_nothing() {
        let env = TestEnv::new().await;
        let component = component(&env).await;

        component.action("action", Value::Bool(false));
        tokio::time::sleep(Duration::from_millis(500)).await;

        assert_eq!(component.changes("output0"), QUIET);

        // The next press still works on its own.
        press(&component, Duration::from_millis(100)).await;
        component.wait_changes("output0", &PULSE).await;

        component.terminate().await;
        env.terminate().await;
    }
}
