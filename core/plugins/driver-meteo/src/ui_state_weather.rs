use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

#[derive(MylifePlugin, Debug, Default)]
#[mylife_plugin(
    description = "Type de temps exposé à l'interface utilisateur, pour choisir une icône",
    usage = "ui"
)]
pub struct UiStateWeather {
    #[mylife_state(
        r#type = "enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}"
    )]
    value: State<String>,
}

impl MylifePluginHooks for UiStateWeather {
    type Error = Infallible;

    fn new(_id: &str, _waker: WakeHandle) -> Self {
        Default::default()
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.value.set(String::from("unknown"));
        Ok(())
    }
}

#[mylife_actions]
impl UiStateWeather {
    #[mylife_action(
        r#type = "enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}"
    )]
    fn set_value(&mut self, arg: String) {
        self.value.set(arg);
    }
}

#[cfg(test)]
mod tests {
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::open_meteo::Weather;

    const PLUGIN: &str = "driver-meteo.ui-state-weather";

    #[tokio::test]
    async fn it_starts_unknown_and_holds_what_it_is_given() {
        let env = TestEnv::new().await;
        let component = env.component(PLUGIN).start().await;

        assert_eq!(
            component.state("value").await,
            Value::Enum(String::from("unknown"))
        );

        for weather in Weather::ALL {
            let value = Value::Enum(weather.as_str().to_owned());

            component.action("setValue", value.clone());
            component.wait_state("value", value).await;
        }

        component.terminate().await;
        env.terminate().await;
    }
}
