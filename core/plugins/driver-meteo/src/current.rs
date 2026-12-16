use std::convert::Infallible;

use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};

use crate::engine::Reader;
use crate::open_meteo::{Now, Weather};

/// The weather now, for display. The states keep their last values while
/// no report comes; the source's `online` tells when that is.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Météo actuelle : température, humidité, vent et type de temps",
    usage = "sensor"
)]
pub struct Current {
    #[mylife_config(description = "Clé de la source météo à suivre")]
    key: String,

    #[mylife_state(description = "Température en °C")]
    temperature: State<f64>,

    #[mylife_state(description = "Humidité relative en %", r#type = "range[0;100]")]
    humidity: State<i64>,

    #[mylife_state(description = "Vitesse du vent en km/h")]
    wind_speed: State<f64>,

    #[mylife_state(description = "Rafales en km/h")]
    wind_gusts: State<f64>,

    #[mylife_state(
        description = "Type de temps, pour choisir une icône",
        r#type = "enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}"
    )]
    weather: State<String>,

    #[mylife_state(description = "Vrai quand le soleil est levé")]
    day: State<bool>,

    waker: WakeHandle,
    reader: Option<Reader>,
}

impl MylifePluginHooks for Current {
    type Error = Infallible;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            temperature: Default::default(),
            humidity: Default::default(),
            wind_speed: Default::default(),
            wind_gusts: Default::default(),
            weather: Default::default(),
            day: Default::default(),
            waker,
            reader: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        self.reader = Some(Reader::open(&self.key, &self.waker));

        self.weather.set(Weather::Unknown.as_str().to_owned());
        self.day.set(true);
        self.read();

        Ok(())
    }

    fn async_handler(&mut self) {
        self.read();
    }
}

impl Current {
    fn read(&mut self) {
        let Some(report) = self.reader.as_ref().and_then(Reader::report) else {
            return;
        };

        let Now {
            temperature,
            humidity,
            wind_speed,
            wind_gusts,
            weather,
            day,
        } = report.now;

        if *self.temperature.get() != temperature {
            self.temperature.set(temperature);
        }

        let humidity = humidity.clamp(0, 100);
        if *self.humidity.get() != humidity {
            self.humidity.set(humidity);
        }

        if *self.wind_speed.get() != wind_speed {
            self.wind_speed.set(wind_speed);
        }

        if *self.wind_gusts.get() != wind_gusts {
            self.wind_gusts.set(wind_gusts);
        }

        if self.weather.get() != weather.as_str() {
            self.weather.set(weather.as_str().to_owned());
        }

        if *self.day.get() != day {
            self.day.set(day);
        }
    }
}

#[mylife_actions]
impl Current {}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::Utc;
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use crate::engine::stores::{self, tests::is_held};
    use crate::open_meteo::tests::report;

    const PLUGIN: &str = "driver-meteo.current";

    fn weather(value: &str) -> Value {
        Value::Enum(value.to_owned())
    }

    #[tokio::test]
    async fn it_shows_the_conditions_of_each_report() {
        let env = TestEnv::new().await;

        let current = env
            .component(PLUGIN)
            .config("key", "meteo-current-follow")
            .start()
            .await;

        assert_eq!(current.state("weather").await, weather("unknown"));

        let store = stores::acquire("meteo-current-follow");
        assert!(store.claim());
        store.publish(Arc::new(report(Utc::now(), &[])));

        current
            .wait_state("weather", weather("partly-cloudy"))
            .await;
        assert_eq!(current.state("temperature").await, Value::Float(12.5));
        assert_eq!(current.state("humidity").await, Value::Range(76));
        assert_eq!(current.state("windSpeed").await, Value::Float(12.2));
        assert_eq!(current.state("windGusts").await, Value::Float(26.6));
        assert_eq!(current.state("day").await, Value::Bool(true));

        drop(store);
        stores::release("meteo-current-follow");
        current.terminate().await;
        env.terminate().await;

        assert!(!is_held("meteo-current-follow"));
    }
}
