use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "ET logique de jusqu'à 8 entrées booléennes",
    usage = "logic"
)]
pub struct BoolAnd {
    id: String,

    #[mylife_config(description = "Nombre d'entrées qui sont utilisées (entre 0 et 8)")]
    used_count: i64,

    state: Vec<bool>,

    #[mylife_state]
    value: State<bool>,
}

impl MylifePluginHooks for BoolAnd {
    type Error = Infallible;

    fn new(id: &str, _waker: WakeHandle) -> Self {
        Self {
            id: String::from(id),
            ..Default::default()
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.state = vec![false; self.used_count.clamp(0, 8) as usize];
        self.recompute();
        Ok(())
    }
}

#[mylife_actions]
impl BoolAnd {
    #[mylife_action]
    fn set_0(&mut self, arg: bool) {
        self.set(0, arg);
    }

    #[mylife_action]
    fn set_1(&mut self, arg: bool) {
        self.set(1, arg);
    }

    #[mylife_action]
    fn set_2(&mut self, arg: bool) {
        self.set(2, arg);
    }

    #[mylife_action]
    fn set_3(&mut self, arg: bool) {
        self.set(3, arg);
    }

    #[mylife_action]
    fn set_4(&mut self, arg: bool) {
        self.set(4, arg);
    }

    #[mylife_action]
    fn set_5(&mut self, arg: bool) {
        self.set(5, arg);
    }

    #[mylife_action]
    fn set_6(&mut self, arg: bool) {
        self.set(6, arg);
    }

    #[mylife_action]
    fn set_7(&mut self, arg: bool) {
        self.set(7, arg);
    }

    fn set(&mut self, index: usize, arg: bool) {
        if index >= self.state.len() {
            tracing::warn!(
                id = self.id,
                index,
                used_count = self.state.len(),
                "got set_<index> called, which is above used_count"
            );
            return;
        }

        self.state[index] = arg;
        self.recompute();
    }

    fn recompute(&mut self) {
        let value = self.state.iter().all(|item| *item);
        self.value.set(value);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.bool-and";

    #[tokio::test]
    async fn it_holds_once_every_used_input_does() {
        let env = TestEnv::new().await;

        let component = env.component(PLUGIN).config("usedCount", 2).start().await;

        assert_eq!(component.state("value").await, Value::Bool(false));

        component.action("set0", Value::Bool(true));
        component.action("set1", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        component.action("set0", Value::Bool(false));
        component.wait_state("value", Value::Bool(false)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn an_input_above_used_count_is_ignored() {
        let env = TestEnv::new().await;

        let component = env.component(PLUGIN).config("usedCount", 1).start().await;

        // Out of range, so it must neither be stored nor stop the component
        // answering the inputs that are in range.
        component.action("set5", Value::Bool(true));

        component.action("set0", Value::Bool(true));
        component.wait_state("value", Value::Bool(true)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_used_count_above_the_eight_inputs_is_capped() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("usedCount", 20).start().await;

        for index in 0..8 {
            component.action(&format!("set{index}"), Value::Bool(true));
        }

        component.wait_state("value", Value::Bool(true)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn with_no_used_input_it_holds() {
        // Nothing to be false, so the conjunction is vacuously true. Worth
        // pinning down, since it is the state a misconfigured component sits in.
        let env = TestEnv::new().await;

        let component = env.component(PLUGIN).config("usedCount", 0).start().await;

        assert_eq!(component.state("value").await, Value::Bool(true));

        component.terminate().await;
        env.terminate().await;
    }
}
