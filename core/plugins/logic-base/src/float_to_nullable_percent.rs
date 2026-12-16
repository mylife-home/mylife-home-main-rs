use std::{convert::Infallible, f64};

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit un décimal en pourcentage entre min et max, -1 en l'absence de valeur",
    usage = "logic"
)]
pub struct FloatToNullablePercent {
    #[mylife_config(description = "Valeur d'entrée pour laquelle la sortie sera à 0%")]
    min: f64,

    #[mylife_config(
        description = "Valeur d'entrée pour laquelle la sortie sera à 100%. Note: si min > max, alors la conversion est dégressive.\nPar exemple si min = 10 et max = 0, alors 10 => 0%, 7.5 => 25%, 5 => 50%, 2.5 => 75%, 0 => 100%."
    )]
    max: f64,

    #[mylife_state(r#type = "range[-1;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for FloatToNullablePercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.value.set(-1);
        Ok(())
    }
}

#[mylife_actions]
impl FloatToNullablePercent {
    #[mylife_action]
    fn set_value(&mut self, arg: f64) {
        if arg.is_nan() {
            self.value.set(-1);
            return;
        }

        let reverse = self.min > self.max;
        let percent = if reverse {
            100 - self.compute(self.max, self.min, arg)
        } else {
            self.compute(self.min, self.max, arg)
        };
        self.value.set(percent);
    }

    fn compute(&self, min: f64, max: f64, arg: f64) -> i64 {
        let arg = arg.clamp(min, max);
        if (max - min).abs() < f64::EPSILON {
            return 0;
        }
        ((arg - min) * 100.0 / (max - min)).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.float-to-nullable-percent";

    async fn component(
        env: &TestEnv,
        min: f64,
        max: f64,
    ) -> core_component_host::testing::Component {
        env.component(PLUGIN)
            .config("min", min)
            .config("max", max)
            .start()
            .await
    }

    #[tokio::test]
    async fn it_starts_null() {
        let env = TestEnv::new().await;
        let component = component(&env, 0.0, 10.0).await;

        assert_eq!(component.state("value").await, Value::Range(-1));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_maps_its_range_onto_a_percent() {
        let env = TestEnv::new().await;
        let component = component(&env, 0.0, 10.0).await;

        component.action("setValue", Value::Float(5.0));
        component.wait_state("value", Value::Range(50)).await;

        component.action("setValue", Value::Float(2.5));
        component.wait_state("value", Value::Range(25)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_min_above_the_max_counts_down() {
        let env = TestEnv::new().await;
        let component = component(&env, 10.0, 0.0).await;

        component.action("setValue", Value::Float(7.5));
        component.wait_state("value", Value::Range(25)).await;

        component.action("setValue", Value::Float(0.0));
        component.wait_state("value", Value::Range(100)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_value_outside_the_range_is_clamped() {
        let env = TestEnv::new().await;
        let component = component(&env, 0.0, 10.0).await;

        component.action("setValue", Value::Float(20.0));
        component.wait_state("value", Value::Range(100)).await;

        component.action("setValue", Value::Float(-20.0));
        component.wait_state("value", Value::Range(0)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn nan_is_null() {
        let env = TestEnv::new().await;
        let component = component(&env, 0.0, 10.0).await;

        component.action("setValue", Value::Float(5.0));
        component.wait_state("value", Value::Range(50)).await;

        component.action("setValue", Value::Float(f64::NAN));
        component.wait_state("value", Value::Range(-1)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
