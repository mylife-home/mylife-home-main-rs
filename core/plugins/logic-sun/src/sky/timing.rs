use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use thiserror::Error;

/// The furthest an offset moves an occurrence. Beyond it, "dawn" would be
/// as much the day before's as the day's own.
const MAX_OFFSET_MINUTES: i64 = 12 * 60;

#[derive(Debug, Error)]
pub enum BadTiming {
    #[error("an offset of {0} minutes is more than 12 hours")]
    Offset(i64),

    #[error("'{value}' is not a time of day for {field}; expected HH:MM")]
    Time { field: &'static str, value: String },

    #[error("earliest {earliest} is after latest {latest}")]
    Crossed {
        earliest: NaiveTime,
        latest: NaiveTime,
    },
}

/// When an occurrence fires: moved by an offset, then held between a
/// time of day it may not come before and one it may not come after.
///
/// The bounds are wall-clock times on the day the moved occurrence falls
/// on, so "sunset, but not after 22:30" reads 22:30 on that evening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    offset: TimeDelta,
    earliest: Option<NaiveTime>,
    latest: Option<NaiveTime>,
}

impl Timing {
    /// Reads the config: an offset in minutes, and bounds as `HH:MM`, each
    /// left empty for none.
    pub fn new(offset_minutes: i64, earliest: &str, latest: &str) -> Result<Self, BadTiming> {
        if offset_minutes.abs() > MAX_OFFSET_MINUTES {
            return Err(BadTiming::Offset(offset_minutes));
        }

        let earliest = time_of_day("earliest", earliest)?;
        let latest = time_of_day("latest", latest)?;

        if let (Some(earliest), Some(latest)) = (earliest, latest)
            && earliest > latest
        {
            return Err(BadTiming::Crossed { earliest, latest });
        }

        Ok(Self {
            offset: TimeDelta::minutes(offset_minutes),
            earliest,
            latest,
        })
    }

    /// When an occurrence at `occurred` fires, the bounds read in `zone`.
    pub fn apply<Tz: TimeZone>(&self, occurred: DateTime<Utc>, zone: &Tz) -> DateTime<Utc> {
        let moved = occurred + self.offset;
        let day = moved.with_timezone(zone).date_naive();

        let mut fires = moved;

        if let Some(earliest) = self.earliest {
            fires = fires.max(at(zone, day, earliest));
        }

        if let Some(latest) = self.latest {
            fires = fires.min(at(zone, day, latest));
        }

        fires
    }
}

fn time_of_day(field: &'static str, value: &str) -> Result<Option<NaiveTime>, BadTiming> {
    if value.is_empty() {
        return Ok(None);
    }

    NaiveTime::parse_from_str(value, "%H:%M")
        .map(Some)
        .map_err(|_| BadTiming::Time {
            field,
            value: value.to_owned(),
        })
}

/// The instant a zone's clocks read `time` on `day`.
///
/// Where a clock change repeats that time, the first of the two. Where it
/// skips it, in the spring, the time an hour later.
fn at<Tz: TimeZone>(zone: &Tz, day: NaiveDate, time: NaiveTime) -> DateTime<Utc> {
    let local = day.and_time(time);

    zone.from_local_datetime(&local)
        .earliest()
        .or_else(|| {
            zone.from_local_datetime(&(local + TimeDelta::hours(1)))
                .earliest()
        })
        .expect("a clock change skips at most an hour")
        .with_timezone(&Utc)
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn paris_winter() -> FixedOffset {
        FixedOffset::east_opt(3600).unwrap()
    }

    fn utc(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    /// Sunset in Paris on 2026-12-15, 16:54 local.
    const SUNSET: &str = "2026-12-15T15:54:00Z";

    #[test]
    fn an_offset_moves_the_occurrence() {
        let timing = Timing::new(-30, "", "").unwrap();

        assert_eq!(
            timing.apply(utc(SUNSET), &paris_winter()),
            utc("2026-12-15T15:24:00Z")
        );
    }

    #[test]
    fn the_bounds_hold_it_within_the_day() {
        let zone = paris_winter();

        let not_after = Timing::new(0, "", "16:30").unwrap();
        assert_eq!(
            not_after.apply(utc(SUNSET), &zone),
            utc("2026-12-15T15:30:00Z")
        );

        let not_before = Timing::new(0, "17:00", "").unwrap();
        assert_eq!(
            not_before.apply(utc(SUNSET), &zone),
            utc("2026-12-15T16:00:00Z")
        );

        let within = Timing::new(0, "16:00", "17:00").unwrap();
        assert_eq!(within.apply(utc(SUNSET), &zone), utc(SUNSET));
    }

    #[test]
    fn the_bounds_apply_after_the_offset() {
        let timing = Timing::new(60, "", "17:30").unwrap();

        assert_eq!(
            timing.apply(utc(SUNSET), &paris_winter()),
            utc("2026-12-15T16:30:00Z")
        );
    }

    #[test]
    fn it_refuses_what_it_cannot_honour() {
        assert!(matches!(
            Timing::new(721, "", ""),
            Err(BadTiming::Offset(721))
        ));
        assert!(Timing::new(-720, "", "").is_ok());

        let error = Timing::new(0, "7h30", "").unwrap_err().to_string();
        assert_eq!(
            error,
            "'7h30' is not a time of day for earliest; expected HH:MM"
        );

        assert!(matches!(
            Timing::new(0, "", "25:00"),
            Err(BadTiming::Time {
                field: "latest",
                ..
            })
        ));

        let error = Timing::new(0, "22:00", "07:00").unwrap_err().to_string();
        assert_eq!(error, "earliest 22:00:00 is after latest 07:00:00");
    }
}
