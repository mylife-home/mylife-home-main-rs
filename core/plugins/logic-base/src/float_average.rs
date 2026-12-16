use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Moyenne de jusqu'à 8 entrées décimales",
    usage = "logic"
)]
pub struct FloatAverage {
    id: String,

    #[mylife_config(description = "Nombre d'entrées qui sont utilisées (entre 0 et 8)")]
    used_count: i64,

    state: Vec<f64>,

    #[mylife_state]
    value: State<f64>,
}

impl MylifePluginHooks for FloatAverage {
    type Error = Infallible;

    fn new(id: &str, _waker: WakeHandle) -> Self {
        Self {
            id: String::from(id),
            ..Default::default()
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.state = vec![f64::NAN; self.used_count.clamp(0, 8) as usize];
        self.recompute();
        Ok(())
    }
}

#[mylife_actions]
impl FloatAverage {
    #[mylife_action]
    fn set_0(&mut self, arg: f64) {
        self.set(0, arg);
    }

    #[mylife_action]
    fn set_1(&mut self, arg: f64) {
        self.set(1, arg);
    }

    #[mylife_action]
    fn set_2(&mut self, arg: f64) {
        self.set(2, arg);
    }

    #[mylife_action]
    fn set_3(&mut self, arg: f64) {
        self.set(3, arg);
    }

    #[mylife_action]
    fn set_4(&mut self, arg: f64) {
        self.set(4, arg);
    }

    #[mylife_action]
    fn set_5(&mut self, arg: f64) {
        self.set(5, arg);
    }

    #[mylife_action]
    fn set_6(&mut self, arg: f64) {
        self.set(6, arg);
    }

    #[mylife_action]
    fn set_7(&mut self, arg: f64) {
        self.set(7, arg);
    }

    fn set(&mut self, index: usize, arg: f64) {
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
        let value = if self.state.is_empty() {
            f64::NAN
        } else {
            self.state.iter().sum::<f64>() / self.state.len() as f64
        };

        self.value.set(value);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.float-average";

    fn is_nan(value: &Value) -> bool {
        value.as_float().is_some_and(f64::is_nan)
    }

    #[tokio::test]
    async fn it_averages_its_used_inputs() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("usedCount", 2).start().await;

        component.action("set0", Value::Float(1.0));
        component.action("set1", Value::Float(3.0));
        component.wait_state("value", Value::Float(2.0)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_holds_nan_until_every_input_has_a_value() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("usedCount", 2).start().await;

        assert!(is_nan(&component.state("value").await));

        // The second input is still NaN, which carries through the sum.
        component.action("set0", Value::Float(1.0));
        component.wait_state_where("value", "NaN", is_nan).await;

        component.action("set1", Value::Float(1.0));
        component.wait_state("value", Value::Float(1.0)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn with_no_used_input_it_holds_nan() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("usedCount", 0).start().await;

        assert!(is_nan(&component.state("value").await));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_used_count_above_the_eight_inputs_is_capped() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("usedCount", 20).start().await;

        for index in 0..8 {
            component.action(&format!("set{index}"), Value::Float(4.0));
        }

        component.wait_state("value", Value::Float(4.0)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
