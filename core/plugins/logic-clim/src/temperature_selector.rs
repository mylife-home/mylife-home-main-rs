use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

const TEMPERATURE_MIN: i64 = 17;
const TEMPERATURE_MAX: i64 = 30;

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Consigne de température de 17 à 30 °C, réglée par les actions up et down",
    usage = "logic"
)]
pub struct TemperatureSelector {
    #[mylife_config]
    initial: i64,

    #[mylife_state(r#type = "range[17;30]")]
    value: State<i64>,
}

impl MylifePluginHooks for TemperatureSelector {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        let initial = self.initial.clamp(TEMPERATURE_MIN, TEMPERATURE_MAX);
        self.value.set(initial);
        Ok(())
    }
}

#[mylife_actions]
impl TemperatureSelector {
    #[mylife_action]
    fn up(&mut self, arg: bool) {
        if arg {
            let value = (*self.value.get() + 1).min(TEMPERATURE_MAX);
            self.value.set(value);
        }
    }

    #[mylife_action]
    fn down(&mut self, arg: bool) {
        if arg {
            let value = (*self.value.get() - 1).max(TEMPERATURE_MIN);
            self.value.set(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    const PLUGIN: &str = "logic-clim.temperature-selector";

    #[tokio::test]
    async fn it_starts_on_its_configured_value() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("initial", 21).start().await;

        assert_eq!(component.state("value").await, Value::Range(21));

        component.terminate().await;
        env.terminate().await;
    }

    #[tokio::test]
    async fn an_initial_outside_the_range_is_clamped() {
        let env = TestEnv::new().await;

        let above = env.component(PLUGIN).config("initial", 50).start().await;
        assert_eq!(above.state("value").await, Value::Range(30));
        above.terminate().await;

        let below = env.component(PLUGIN).config("initial", 0).start().await;
        assert_eq!(below.state("value").await, Value::Range(17));
        below.terminate().await;

        env.terminate().await;
    }

    #[tokio::test]
    async fn up_and_down_stop_at_the_bounds() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).config("initial", 29).start().await;

        component.action("up", Value::Bool(true));
        component.wait_state("value", Value::Range(30)).await;

        component.action("up", Value::Bool(true));
        component.wait_state("value", Value::Range(30)).await;

        // The release of a push button, which must not move the value.
        component.action("down", Value::Bool(false));
        component.wait_state("value", Value::Range(30)).await;

        component.action("down", Value::Bool(true));
        component.wait_state("value", Value::Range(29)).await;

        component.terminate().await;
        env.terminate().await;
    }
}
