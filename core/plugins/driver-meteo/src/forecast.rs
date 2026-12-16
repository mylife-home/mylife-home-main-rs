use chrono::{DateTime, Local, Utc};
use core_plugin_macros::{MylifePlugin, mylife_actions};
use core_plugin_runtime::{MylifePluginHooks, State, WakeHandle};
use thiserror::Error;

use crate::engine::Reader;
use crate::open_meteo::{DAYS, Day, Weather};

#[derive(Debug, Error)]
#[error("day must be between 0 and {last}, got {day}", last = DAYS - 1, day = .0)]
pub struct BadDay(i64);

/// One day's forecast, for display. Following a day further than the
/// report reaches, or without a report, it shows an unknown day.
#[derive(MylifePlugin, Debug)]
#[mylife_plugin(
    description = "Prévision d'un jour : type de temps, températures et pluie",
    usage = "sensor"
)]
pub struct Forecast {
    #[mylife_config(description = "Clé de la source météo à suivre")]
    key: String,

    #[mylife_config(description = "Jour suivi : 0 pour aujourd'hui, 1 pour demain, jusqu'à 6")]
    day: i64,

    #[mylife_state(
        description = "Type de temps, pour choisir une icône",
        r#type = "enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}"
    )]
    weather: State<String>,

    #[mylife_state(description = "Température minimale en °C")]
    temperature_min: State<f64>,

    #[mylife_state(description = "Température maximale en °C")]
    temperature_max: State<f64>,

    #[mylife_state(description = "Pluie prévue en mm")]
    precipitation: State<f64>,

    #[mylife_state(description = "Probabilité de pluie en %", r#type = "range[0;100]")]
    precipitation_probability: State<i64>,

    #[mylife_state(description = "Début du jour suivi, au 1er janvier 1970 s'il n'est pas connu")]
    date: State<DateTime<Local>>,

    waker: WakeHandle,
    reader: Option<Reader>,
}

impl MylifePluginHooks for Forecast {
    type Error = BadDay;

    fn new(_id: &str, waker: WakeHandle) -> Self {
        Self {
            key: String::new(),
            day: 0,
            weather: Default::default(),
            temperature_min: Default::default(),
            temperature_max: Default::default(),
            precipitation: Default::default(),
            precipitation_probability: Default::default(),
            date: Default::default(),
            waker,
            reader: None,
        }
    }

    fn init(&mut self) -> Result<(), Self::Error> {
        if !(0..DAYS).contains(&self.day) {
            return Err(BadDay(self.day));
        }

        self.reader = Some(Reader::open(&self.key, &self.waker));

        self.weather.set(Weather::Unknown.as_str().to_owned());
        self.read();

        Ok(())
    }

    fn async_handler(&mut self) {
        self.read();
    }
}

impl Forecast {
    fn read(&mut self) {
        let report = self.reader.as_ref().and_then(Reader::report);
        let day = report
            .as_deref()
            .and_then(|report| report.day(Utc::now(), self.day));

        let unknown = Day {
            start: DateTime::default(),
            weather: Weather::Unknown,
            temperature_min: 0.0,
            temperature_max: 0.0,
            precipitation: 0.0,
            precipitation_probability: 0,
        };

        self.show(day.unwrap_or(&unknown));
    }

    fn show(&mut self, day: &Day) {
        if self.weather.get() != day.weather.as_str() {
            self.weather.set(day.weather.as_str().to_owned());
        }

        if *self.temperature_min.get() != day.temperature_min {
            self.temperature_min.set(day.temperature_min);
        }

        if *self.temperature_max.get() != day.temperature_max {
            self.temperature_max.set(day.temperature_max);
        }

        if *self.precipitation.get() != day.precipitation {
            self.precipitation.set(day.precipitation);
        }

        let probability = day.precipitation_probability.clamp(0, 100);
        if *self.precipitation_probability.get() != probability {
            self.precipitation_probability.set(probability);
        }

        let date = day.start.with_timezone(&Local);
        if *self.date.get() != date {
            self.date.set(date);
        }
    }
}

#[mylife_actions]
impl Forecast {}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::TimeDelta;
    use core_component_host::testing::TestEnv;
    use core_plugin_runtime::runtime::Value;

    use super::*;
    use crate::engine::stores::{self, tests::is_held};
    use crate::open_meteo::tests::report;

    const PLUGIN: &str = "driver-meteo.forecast";

    fn weather(value: &str) -> Value {
        Value::Enum(value.to_owned())
    }

    #[tokio::test]
    async fn it_follows_its_day_in_each_report() {
        let env = TestEnv::new().await;

        let tomorrow = env
            .component(PLUGIN)
            .config("key", "meteo-forecast-follow")
            .config("day", 1_i64)
            .start()
            .await;

        let far = env
            .component(PLUGIN)
            .config("key", "meteo-forecast-follow")
            .config("day", 5_i64)
            .start()
            .await;

        assert_eq!(tomorrow.state("weather").await, weather("unknown"));

        let now = Utc::now();
        let store = stores::acquire("meteo-forecast-follow");
        assert!(store.claim());
        store.publish(Arc::new(report(now, &[])));

        tomorrow.wait_state("weather", weather("rain")).await;
        assert_eq!(tomorrow.state("temperatureMin").await, Value::Float(3.0));
        assert_eq!(tomorrow.state("temperatureMax").await, Value::Float(11.0));
        assert_eq!(tomorrow.state("precipitation").await, Value::Float(1.5));
        assert_eq!(
            tomorrow.state("precipitationProbability").await,
            Value::Range(20)
        );

        let midnight = now.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
        assert_eq!(
            tomorrow.state("date").await,
            Value::Datetime(midnight + TimeDelta::days(1))
        );

        // The test report holds three days.
        assert_eq!(far.state("weather").await, weather("unknown"));
        assert_eq!(
            far.state("date").await,
            Value::Datetime(DateTime::default())
        );

        drop(store);
        stores::release("meteo-forecast-follow");
        tomorrow.terminate().await;
        far.terminate().await;
        env.terminate().await;

        assert!(!is_held("meteo-forecast-follow"));
    }

    #[tokio::test]
    async fn it_refuses_a_day_past_the_forecast() {
        let env = TestEnv::new().await;

        let error = env
            .component(PLUGIN)
            .config("key", "meteo-forecast-bad")
            .config("day", 7_i64)
            .try_start()
            .await
            .expect_err("a day past the forecast must not start")
            .to_string();

        assert!(
            error.contains("day must be between 0 and 6, got 7"),
            "{error}"
        );
        assert!(!is_held("meteo-forecast-bad"));

        env.terminate().await;
    }
}
