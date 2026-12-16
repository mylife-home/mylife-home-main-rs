use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Convertit un booléen en pourcentage : high si vrai, low si faux",
    usage = "logic"
)]
pub struct BinaryToPercent {
    #[mylife_config]
    low: i64,

    #[mylife_config]
    high: i64,

    #[mylife_state(r#type = "range[0;100]")]
    value: State<i64>,
}

impl MylifePluginHooks for BinaryToPercent {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.low = self.low.clamp(0, 100);
        self.high = self.high.clamp(0, 100);
        self.value.set(self.low);
        Ok(())
    }
}

#[mylife_actions]
impl BinaryToPercent {
    #[mylife_action]
    fn set_value(&mut self, arg: bool) {
        self.value.set(if arg { self.high } else { self.low });
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-base.binary-to-percent";

    #[tokio::test]
    async fn it_starts_on_its_low_bound() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("low", 10)
            .config("high", 90)
            .start()
            .await;

        assert_eq!(component.state("value").await, Value::Range(10));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn it_swings_between_its_bounds() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("low", 10)
            .config("high", 90)
            .start()
            .await;

        component.action("setValue", Value::Bool(true));
        component.wait_state("value", Value::Range(90)).await;

        component.action("setValue", Value::Bool(false));
        component.wait_state("value", Value::Range(10)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn bounds_outside_the_percent_range_are_clamped() {
        let env = TestEnv::new().await;

        let component = env
            .component(PLUGIN)
            .config("low", -40)
            .config("high", 300)
            .start()
            .await;

        assert_eq!(component.state("value").await, Value::Range(0));

        component.action("setValue", Value::Bool(true));
        component.wait_state("value", Value::Range(100)).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn a_component_missing_a_config_key_does_not_start() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("low", 10)
            .try_start()
            .await
            .expect_err("a component without 'high' must not start");

        assert!(
            error.to_string().contains("high"),
            "the error should name the missing key, got: {error}"
        );

        env.terminate().await;
    }
}
