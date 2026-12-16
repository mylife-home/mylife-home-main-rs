use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use serde::Deserialize;
use thiserror::Error;

use super::{AHEAD_HOURS, Coordinates, DAYS, Day, Hour, Now, PAST_HOURS, Report, Weather};

const ENDPOINT: &str = "https://api.open-meteo.com/v1/forecast";
const TIMEOUT: Duration = Duration::from_secs(30);

const HOURLY: &str = "et0_fao_evapotranspiration,precipitation";
const DAILY: &str = "weather_code,temperature_2m_min,temperature_2m_max,precipitation_sum,precipitation_probability_max";
const CURRENT: &str =
    "temperature_2m,relative_humidity_2m,wind_speed_10m,wind_gusts_10m,weather_code,is_day";

#[derive(Debug, Error)]
pub enum FetchError {
    #[error("could not reach open-meteo: {0}")]
    Unreachable(#[from] reqwest::Error),

    #[error("open-meteo refused with {status}: {reason}")]
    Refused { status: StatusCode, reason: String },

    #[error("open-meteo answered something unreadable: {0}")]
    Unreadable(#[from] serde_json::Error),

    #[error("open-meteo answered series of different lengths for {0}")]
    Ragged(&'static str),
}

/// Fetches reports. No key is needed.
#[derive(Debug)]
pub struct Client(reqwest::Client);

impl Client {
    pub fn new() -> Result<Self, reqwest::Error> {
        Ok(Self(reqwest::Client::builder().timeout(TIMEOUT).build()?))
    }

    pub async fn fetch(&self, coordinates: Coordinates) -> Result<Report, FetchError> {
        // Times come as Unix seconds whatever the zone, so only the daily
        // series, which needs local days, depends on `timezone`.
        let query = [
            ("latitude", coordinates.latitude().to_string()),
            ("longitude", coordinates.longitude().to_string()),
            ("hourly", HOURLY.to_owned()),
            ("past_hours", PAST_HOURS.to_string()),
            ("forecast_hours", AHEAD_HOURS.to_string()),
            ("daily", DAILY.to_owned()),
            ("forecast_days", DAYS.to_string()),
            ("current", CURRENT.to_owned()),
            ("timeformat", "unixtime".to_owned()),
            ("timezone", "auto".to_owned()),
        ];

        let response = self.0.get(ENDPOINT).query(&query).send().await?;
        let status = response.status();
        let body = response.bytes().await?;

        if !status.is_success() {
            return Err(FetchError::Refused {
                status,
                reason: reason(&body),
            });
        }

        parse(&body, Utc::now())
    }
}

/// The reason open-meteo gives with an error, or the body as it came.
fn reason(body: &[u8]) -> String {
    #[derive(Deserialize)]
    struct Refusal {
        reason: String,
    }

    serde_json::from_slice::<Refusal>(body)
        .map(|refusal| refusal.reason)
        .unwrap_or_else(|_| String::from_utf8_lossy(body).into_owned())
}

#[derive(Deserialize)]
struct Answer {
    hourly: Hourly,
    daily: Daily,
    current: Current,
}

#[derive(Deserialize)]
struct Hourly {
    time: Vec<i64>,
    et0_fao_evapotranspiration: Vec<Option<f64>>,
    precipitation: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct Daily {
    time: Vec<i64>,
    weather_code: Vec<Option<i64>>,
    temperature_2m_min: Vec<Option<f64>>,
    temperature_2m_max: Vec<Option<f64>>,
    precipitation_sum: Vec<Option<f64>>,
    precipitation_probability_max: Vec<Option<i64>>,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: Option<f64>,
    relative_humidity_2m: Option<i64>,
    wind_speed_10m: Option<f64>,
    wind_gusts_10m: Option<f64>,
    weather_code: Option<i64>,
    is_day: Option<i64>,
}

fn parse(body: &[u8], fetched: DateTime<Utc>) -> Result<Report, FetchError> {
    let answer: Answer = serde_json::from_slice(body)?;

    let Hourly {
        time,
        et0_fao_evapotranspiration,
        precipitation,
    } = answer.hourly;

    if et0_fao_evapotranspiration.len() != time.len() || precipitation.len() != time.len() {
        return Err(FetchError::Ragged("hourly"));
    }

    let hours = time
        .iter()
        .zip(et0_fao_evapotranspiration)
        .zip(precipitation)
        .map(|((&end, et0), precipitation)| Hour {
            end: instant(end),
            et0: et0.unwrap_or_default(),
            precipitation: precipitation.unwrap_or_default(),
        })
        .collect();

    let daily = answer.daily;
    let count = daily.time.len();

    if [
        daily.weather_code.len(),
        daily.temperature_2m_min.len(),
        daily.temperature_2m_max.len(),
        daily.precipitation_sum.len(),
        daily.precipitation_probability_max.len(),
    ]
    .iter()
    .any(|&len| len != count)
    {
        return Err(FetchError::Ragged("daily"));
    }

    let days = (0..count)
        .map(|index| Day {
            start: instant(daily.time[index]),
            weather: Weather::from_wmo(daily.weather_code[index]),
            temperature_min: daily.temperature_2m_min[index].unwrap_or_default(),
            temperature_max: daily.temperature_2m_max[index].unwrap_or_default(),
            precipitation: daily.precipitation_sum[index].unwrap_or_default(),
            precipitation_probability: daily.precipitation_probability_max[index]
                .unwrap_or_default(),
        })
        .collect();

    let current = answer.current;
    let now = Now {
        temperature: current.temperature_2m.unwrap_or_default(),
        humidity: current.relative_humidity_2m.unwrap_or_default(),
        wind_speed: current.wind_speed_10m.unwrap_or_default(),
        wind_gusts: current.wind_gusts_10m.unwrap_or_default(),
        weather: Weather::from_wmo(current.weather_code),
        day: current.is_day.unwrap_or(1) != 0,
    };

    Ok(Report {
        fetched,
        hours,
        days,
        now,
    })
}

fn instant(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = r#"{
        "latitude": 48.86, "longitude": 2.35, "utc_offset_seconds": 3600, "timezone": "Europe/Paris",
        "current_units": { "time": "unixtime" },
        "current": {
            "time": 1797426000, "interval": 900, "temperature_2m": 10.3, "relative_humidity_2m": 76,
            "wind_speed_10m": 12.2, "wind_gusts_10m": 26.6, "weather_code": 3, "is_day": 0
        },
        "hourly": {
            "time": [1797422400, 1797426000],
            "et0_fao_evapotranspiration": [0.02, null],
            "precipitation": [0.1, 0.0]
        },
        "daily": {
            "time": [1797375600, 1797462000],
            "weather_code": [61, null],
            "temperature_2m_min": [4.1, 3.0],
            "temperature_2m_max": [10.6, 10.8],
            "precipitation_sum": [2.4, 1.0],
            "precipitation_probability_max": [75, null]
        }
    }"#;

    fn fetched() -> DateTime<Utc> {
        "2026-12-16T14:05:00Z".parse().unwrap()
    }

    #[test]
    fn it_reads_an_answer() {
        let report = parse(ANSWER.as_bytes(), fetched()).unwrap();

        assert_eq!(report.fetched, fetched());
        assert_eq!(
            report.hours,
            [
                Hour {
                    end: instant(1797422400),
                    et0: 0.02,
                    precipitation: 0.1,
                },
                Hour {
                    end: instant(1797426000),
                    et0: 0.0,
                    precipitation: 0.0,
                },
            ]
        );

        assert_eq!(report.days.len(), 2);
        assert_eq!(report.days[0].start, instant(1797375600));
        assert_eq!(report.days[0].weather, Weather::Rain);
        assert_eq!(report.days[0].temperature_max, 10.6);
        assert_eq!(report.days[0].precipitation_probability, 75);
        assert_eq!(report.days[1].weather, Weather::Unknown);
        assert_eq!(report.days[1].precipitation_probability, 0);

        assert_eq!(
            report.now,
            Now {
                temperature: 10.3,
                humidity: 76,
                wind_speed: 12.2,
                wind_gusts: 26.6,
                weather: Weather::Cloudy,
                day: false,
            }
        );
    }

    #[test]
    fn it_refuses_series_that_do_not_line_up() {
        let ragged = ANSWER.replace("[0.1, 0.0]", "[0.1]");

        assert!(matches!(
            parse(ragged.as_bytes(), fetched()),
            Err(FetchError::Ragged("hourly"))
        ));
    }

    #[test]
    fn it_reads_the_reason_open_meteo_gives() {
        let body = br#"{"error":true,"reason":"Latitude must be in range of -90 to 90"}"#;

        assert_eq!(reason(body), "Latitude must be in range of -90 to 90");
        assert_eq!(reason(b"Bad Gateway"), "Bad Gateway");
    }
}
