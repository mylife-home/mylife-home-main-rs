use chrono::{DateTime, TimeDelta, Utc};

use super::Weather;

/// A report older than this no longer speaks for the garden.
const FRESH_FOR: TimeDelta = TimeDelta::hours(6);

/// One fetch's worth of weather.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub fetched: DateTime<Utc>,

    /// Hour by hour, from a week back to two days ahead.
    pub hours: Vec<Hour>,

    /// Day by day, local days, today first.
    pub days: Vec<Day>,

    pub now: Now,
}

/// The hour ending at `end`. Missing values count as zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Hour {
    pub end: DateTime<Utc>,

    /// Reference evapotranspiration, in mm.
    pub et0: f64,

    /// In mm.
    pub precipitation: f64,
}

/// The local day starting at `start`.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    pub start: DateTime<Utc>,
    pub weather: Weather,
    pub temperature_min: f64,
    pub temperature_max: f64,

    /// In mm.
    pub precipitation: f64,

    /// In %.
    pub precipitation_probability: i64,
}

/// The conditions at the time of the fetch.
#[derive(Debug, Clone, PartialEq)]
pub struct Now {
    pub temperature: f64,

    /// In %.
    pub humidity: i64,

    /// In km/h.
    pub wind_speed: f64,

    /// In km/h.
    pub wind_gusts: f64,

    pub weather: Weather,

    /// Whether the sun is up.
    pub day: bool,
}

impl Report {
    pub fn is_fresh(&self, at: DateTime<Utc>) -> bool {
        at - self.fetched <= FRESH_FOR
    }

    /// Rain minus evapotranspiration over the `hours` ending at `at`, plus
    /// the rain forecast over the `ahead` hours after it, in mm. Positive
    /// when the garden got more water than it lost.
    pub fn balance(&self, at: DateTime<Utc>, hours: i64, ahead: i64) -> f64 {
        let since = at - TimeDelta::hours(hours);
        let until = at + TimeDelta::hours(ahead);

        self.hours
            .iter()
            .map(|hour| {
                if hour.end > since && hour.end <= at {
                    hour.precipitation - hour.et0
                } else if hour.end > at && hour.end <= until {
                    hour.precipitation
                } else {
                    0.0
                }
            })
            .sum()
    }

    /// The day `offset` days after the one `at` falls in.
    pub fn day(&self, at: DateTime<Utc>, offset: i64) -> Option<&Day> {
        let today = self.days.iter().rposition(|day| day.start <= at)?;

        self.days.get(today + usize::try_from(offset).ok()?)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A report fetched at `at`, with `hourly` as (hours from `at` to the
    /// hour's end, et0, precipitation), and days starting at midnight UTC.
    pub fn report(at: DateTime<Utc>, hourly: &[(f64, f64, f64)]) -> Report {
        let midnight = at.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();

        Report {
            fetched: at,
            hours: hourly
                .iter()
                .map(|&(offset, et0, precipitation)| Hour {
                    end: at + TimeDelta::seconds((offset * 3600.0) as i64),
                    et0,
                    precipitation,
                })
                .collect(),
            days: (0..3)
                .map(|index| Day {
                    start: midnight + TimeDelta::days(index),
                    weather: [Weather::Clear, Weather::Rain, Weather::Snow][index as usize],
                    temperature_min: 2.0 + index as f64,
                    temperature_max: 10.0 + index as f64,
                    precipitation: 1.5 * index as f64,
                    precipitation_probability: 20 * index,
                })
                .collect(),
            now: Now {
                temperature: 12.5,
                humidity: 76,
                wind_speed: 12.2,
                wind_gusts: 26.6,
                weather: Weather::PartlyCloudy,
                day: true,
            },
        }
    }

    fn at() -> DateTime<Utc> {
        "2026-07-15T03:00:00Z".parse().unwrap()
    }

    #[test]
    fn the_balance_counts_the_past_window_and_the_rain_ahead() {
        let report = report(
            at(),
            &[
                (-73.0, 9.0, 9.0), // before the window
                (-72.0, 9.0, 9.0), // ends on its start, so before it
                (-71.0, 0.5, 0.0),
                (-10.0, 0.4, 3.0),
                (0.0, 0.1, 0.0), // ends now, so inside
                (1.0, 0.2, 2.0), // ahead: rain only
                (12.0, 0.2, 1.0),
                (13.0, 0.2, 7.0), // past the forecast window
            ],
        );

        let balance = report.balance(at(), 72, 12);
        assert!(
            (balance - (-0.5 + 2.6 - 0.1 + 2.0 + 1.0)).abs() < 1e-9,
            "{balance}"
        );

        let balance = report.balance(at(), 72, 0);
        assert!((balance - 2.0).abs() < 1e-9, "{balance}");
    }

    #[test]
    fn a_report_goes_stale_after_six_hours() {
        let report = report(at(), &[]);

        assert!(report.is_fresh(at() + TimeDelta::hours(6)));
        assert!(!report.is_fresh(at() + TimeDelta::hours(6) + TimeDelta::seconds(1)));
    }

    #[test]
    fn days_count_from_the_one_now_falls_in() {
        let report = report(at(), &[]);

        assert_eq!(report.day(at(), 0).unwrap().weather, Weather::Clear);
        assert_eq!(report.day(at(), 2).unwrap().weather, Weather::Snow);
        assert_eq!(report.day(at(), 3), None);

        // Past midnight, the report's first day is yesterday.
        let tomorrow = at() + TimeDelta::days(1);
        assert_eq!(report.day(tomorrow, 0).unwrap().weather, Weather::Rain);
        assert_eq!(report.day(tomorrow, 2), None);
    }
}
