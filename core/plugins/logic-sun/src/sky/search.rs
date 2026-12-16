use chrono::{DateTime, Datelike, TimeDelta, TimeZone, Utc};
use solar_positioning::{SolarEvents, SolarPositions, delta_t, time::JulianDate};

use super::{Horizon, Occurrence, Place, Timing};

/// The Julian day the Unix epoch falls on.
const UNIX_EPOCH_JULIAN: f64 = 2_440_587.5;

const MILLIS_PER_DAY: f64 = 86_400_000.0;

/// Each call to the crate searches this many days.
const WINDOW_DAYS: f64 = 2.0;

/// How far a search goes before giving up, in windows. 400 days outlasts
/// any absence outside the polar circles, such as the weeks around
/// midsummer when astronomical twilight never comes to Paris.
const WINDOWS: usize = 200;

/// Delta T for a date its fit does not cover, in seconds. The fit runs to
/// the year 3000, so this is never read in practice.
const FALLBACK_DELTA_T: f64 = 69.0;

/// How far past a crossing the next search starts. The crate places a
/// crossing to within 100 ms, so a search from right on it could find the
/// same one again.
const PAST_CROSSING: TimeDelta = TimeDelta::seconds(1);

fn julian(at: DateTime<Utc>) -> f64 {
    at.timestamp_millis() as f64 / MILLIS_PER_DAY + UNIX_EPOCH_JULIAN
}

fn instant(julian: f64) -> DateTime<Utc> {
    let millis = ((julian - UNIX_EPOCH_JULIAN) * MILLIS_PER_DAY).round() as i64;
    DateTime::from_timestamp_millis(millis).expect("a searched day is within chrono's range")
}

/// TT minus UT, in seconds, which the crate needs alongside a UT instant.
fn delta_t_at(at: DateTime<Utc>) -> f64 {
    delta_t::estimate_from_date(at.year(), at.month()).unwrap_or(FALLBACK_DELTA_T)
}

/// The first time after `after` the sun comes to `occurrence`, if it does
/// within the search span.
fn next_occurrence(
    place: Place,
    occurrence: Occurrence,
    after: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let events = SolarEvents::new();
    let location = place.location();
    let mut start = julian(after);

    for _ in 0..WINDOWS {
        let end = start + WINDOW_DAYS;
        let delta_t = delta_t_at(instant(start));

        let found = match occurrence {
            Occurrence::Rise(horizon) => {
                events.next_rise_from_julian(start, end, location, delta_t, horizon.solar())
            }
            Occurrence::Set(horizon) => {
                events.next_set_from_julian(start, end, location, delta_t, horizon.solar())
            }
            Occurrence::Noon => {
                events.next_transit_from_julian(start, end, location.longitude, delta_t)
            }
        };

        match found {
            Ok(Some(found)) => return Some(instant(found)),
            Ok(None) => start = end,
            Err(error) => {
                tracing::error!(%error, ?occurrence, ?place, "the sun could not be searched");
                return None;
            }
        }
    }

    None
}

/// The sun's elevation at `at`, in degrees, at sea level and without
/// refraction, as the crate's crossing searches reckon it.
fn elevation(place: Place, at: DateTime<Utc>) -> Option<f64> {
    let position = JulianDate::new(julian(at), delta_t_at(at))
        .and_then(|time| SolarPositions::new().at_from_julian(time, place.location(), 0.0, None));

    match position {
        Ok(position) => Some(position.elevation_angle()),
        Err(error) => {
            tracing::error!(%error, ?place, "the sun could not be placed");
            None
        }
    }
}

/// When an event next fires after `after`, its bounds read in `zone`: the
/// first occurrence that, once timed, falls after it.
pub fn next_firing<Tz: TimeZone>(
    place: Place,
    occurrence: Occurrence,
    timing: Timing,
    after: DateTime<Utc>,
    zone: &Tz,
) -> Option<DateTime<Utc>> {
    // Timing moves an occurrence by up to 12 hours, then within its day, so
    // one from as far back as this can still fire after `after`.
    let mut cursor = after - TimeDelta::days(2);

    loop {
        let occurred = next_occurrence(place, occurrence, cursor)?;
        let fires = timing.apply(occurred, zone);

        if fires > after {
            return Some(fires);
        }

        cursor = occurred + PAST_CROSSING;
    }
}

/// Where the sun stands against a horizon, and when that next changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub above: bool,
    pub next_rise: Option<DateTime<Utc>>,
    pub next_set: Option<DateTime<Utc>>,
    /// When to read again: just past the next crossing, or at the end of
    /// the search span when there is none in it.
    pub expires: DateTime<Utc>,
}

/// Reads the sun against `horizon` at `at`.
pub fn read(place: Place, horizon: Horizon, at: DateTime<Utc>) -> Reading {
    let next_rise = next_occurrence(place, Occurrence::Rise(horizon), at);
    let next_set = next_occurrence(place, Occurrence::Set(horizon), at);

    // The sun is up exactly when the next crossing is on the way down, which
    // keeps the value in step with the crossings themselves. Only with no
    // crossing in sight is the elevation itself compared.
    let above = match (next_rise, next_set) {
        (Some(rise), Some(set)) => set < rise,
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (None, None) => {
            elevation(place, at).is_some_and(|elevation| elevation > horizon.elevation())
        }
    };

    let expires = match (next_rise, next_set) {
        (Some(rise), Some(set)) => rise.min(set) + PAST_CROSSING,
        (Some(crossing), None) | (None, Some(crossing)) => crossing + PAST_CROSSING,
        (None, None) => at + TimeDelta::days((WINDOW_DAYS as usize * WINDOWS) as i64),
    };

    Reading {
        above,
        next_rise,
        next_set,
        expires,
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn paris() -> Place {
        Place::new(48.8566, 2.3522).unwrap()
    }

    fn paris_winter() -> FixedOffset {
        FixedOffset::east_opt(3600).unwrap()
    }

    fn utc(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    /// Within two seconds: the published almanac gives whole minutes, so
    /// what this pins is the conversion to and from Julian days.
    fn assert_near(actual: Option<DateTime<Utc>>, expected: &str) {
        let actual = actual.expect("an occurrence");
        let gap = (actual - utc(expected)).abs();
        assert!(gap < TimeDelta::seconds(2), "{actual} is not {expected}");
    }

    #[test]
    fn julian_days_round_trip() {
        let at = utc("2026-12-15T15:54:00.679Z");
        assert_eq!(instant(julian(at)), at);
        assert_eq!(julian(utc("1970-01-01T00:00:00Z")), UNIX_EPOCH_JULIAN);
    }

    #[test]
    fn it_finds_the_days_occurrences() {
        let noon = utc("2026-12-15T11:00:00Z");

        assert_near(
            next_occurrence(paris(), Occurrence::Set(Horizon::SunriseSunset), noon),
            "2026-12-15T15:54:00.679Z",
        );
        assert_near(
            next_occurrence(paris(), Occurrence::Rise(Horizon::SunriseSunset), noon),
            "2026-12-16T07:38:04.453Z",
        );
        assert_near(
            next_occurrence(paris(), Occurrence::Set(Horizon::Civil), noon),
            "2026-12-15T16:31:12.678Z",
        );
        assert_near(
            next_occurrence(paris(), Occurrence::Noon, noon),
            "2026-12-15T11:45:42.542Z",
        );
    }

    #[test]
    fn it_searches_past_a_season_without_the_occurrence() {
        let midsummer = utc("2027-06-20T12:00:00Z");
        let dawn = next_occurrence(paris(), Occurrence::Rise(Horizon::Astronomical), midsummer)
            .expect("astronomical dawn comes back in the summer");

        assert!(dawn - midsummer > TimeDelta::days(5), "{dawn}");
    }

    #[test]
    fn an_event_fires_once_per_day() {
        let sunset = Occurrence::Set(Horizon::SunriseSunset);
        let timing = Timing::new(0, "", "16:30").unwrap();
        let zone = paris_winter();

        let first = next_firing(paris(), sunset, timing, utc("2026-12-15T11:00:00Z"), &zone);
        assert_eq!(first, Some(utc("2026-12-15T15:30:00Z")));

        let second = next_firing(paris(), sunset, timing, first.unwrap(), &zone);
        assert_eq!(second, Some(utc("2026-12-16T15:30:00Z")));
    }

    #[test]
    fn an_event_moved_back_before_the_search_still_fires() {
        // Sunrise at 08:38, fired twelve hours early: the evening before.
        let timing = Timing::new(-12 * 60, "", "").unwrap();
        let sunrise = Occurrence::Rise(Horizon::SunriseSunset);

        let fires = next_firing(
            paris(),
            sunrise,
            timing,
            utc("2026-12-15T19:00:00Z"),
            &paris_winter(),
        );

        assert_near(fires, "2026-12-15T19:38:04.453Z");
    }

    #[test]
    fn it_reads_the_day_and_the_night() {
        let day = read(paris(), Horizon::SunriseSunset, utc("2026-12-15T11:00:00Z"));
        assert!(day.above);
        assert_near(day.next_set, "2026-12-15T15:54:00.679Z");
        assert_near(day.next_rise, "2026-12-16T07:38:04.453Z");
        assert_eq!(day.expires, day.next_set.unwrap() + PAST_CROSSING);

        let night = read(paris(), Horizon::SunriseSunset, utc("2026-12-15T21:00:00Z"));
        assert!(!night.above);
        assert_eq!(night.expires, night.next_rise.unwrap() + PAST_CROSSING);
    }

    #[test]
    fn a_midsummer_night_never_gets_astronomically_dark() {
        let midnight = utc("2027-06-20T22:00:00Z");
        let reading = read(paris(), Horizon::Astronomical, midnight);

        assert!(reading.above);
        assert!(
            reading.expires - midnight > TimeDelta::days(5),
            "{reading:?}"
        );
    }
}
