use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

const TEMPERATURE_MIN: i64 = 17;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Choisit le mode de climatisation : arrêt si inactif, froid au-dessus du seuil de température, chaud en dessous",
    usage = "logic"
)]
pub struct ModeSelector {
    #[mylife_config]
    temperature_threshold: i64,

    #[mylife_state(r#type = "enum{cool,dry,fan-only,heat,heat-cool,off}")]
    mode: State<String>,

    #[mylife_state]
    active: State<bool>,

    #[mylife_state(r#type = "range[17;30]")]
    temperature: State<i64>,
}

impl MylifePluginHooks for ModeSelector {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.temperature.set(TEMPERATURE_MIN);
        self.compute_mode();
        Ok(())
    }
}

#[mylife_actions]
impl ModeSelector {
    #[mylife_action(r#type = "range[17;30]")]
    fn set_temperature(&mut self, arg: i64) {
        self.temperature.set(arg);
        self.compute_mode();
    }

    #[mylife_action]
    fn set_active(&mut self, arg: bool) {
        self.active.set(arg);
        self.compute_mode();
    }
}

impl ModeSelector {
    fn compute_mode(&mut self) {
        let mode = if !*self.active.get() {
            "off"
        } else if *self.temperature.get() > self.temperature_threshold {
            "cool"
        } else {
            "heat"
        };

        self.mode.set(String::from(mode));
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.mode-selector";

    fn mode(value: &str) -> Value {
        Value::Enum(String::from(value))
    }

    #[tokio::test]
    async fn it_starts_off_on_its_lowest_temperature() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("temperatureThreshold", 22)
            .start()
            .await;

        assert_eq!(component.state("temperature").await, Value::Range(17));
        assert_eq!(component.state("active").await, Value::Bool(false));
        assert_eq!(component.state("mode").await, mode("off"));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn the_threshold_decides_between_heat_and_cool() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("temperatureThreshold", 22)
            .start()
            .await;

        component.action("setActive", Value::Bool(true));
        component.wait_state("mode", mode("heat")).await;

        component.action("setTemperature", Value::Range(23));
        component.wait_state("mode", mode("cool")).await;

        // The threshold itself still heats, since only above it cools.
        component.action("setTemperature", Value::Range(22));
        component.wait_state("mode", mode("heat")).await;

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn an_inactive_selector_stays_off_whatever_the_temperature() {
        let env = TestEnv::new().await;
        let component = env
            .component(PLUGIN)
            .config("temperatureThreshold", 22)
            .start()
            .await;

        component.action("setTemperature", Value::Range(30));
        component.wait_state("temperature", Value::Range(30)).await;
        assert_eq!(component.state("mode").await, mode("off"));

        component.terminate().await;
        env.terminate().await;
    }
}
