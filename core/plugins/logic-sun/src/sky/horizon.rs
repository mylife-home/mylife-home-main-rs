use std::str::FromStr;

use solar_positioning::Horizon as SolarHorizon;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("'{0}' is not a horizon; expected sunrise-sunset, civil, nautical or astronomical")]
pub struct UnknownHorizon(String);

/// Where the sun counts as risen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Horizon {
    /// The upper limb on the horizon, refraction included: sunrise and sunset.
    SunriseSunset,
    /// Six degrees below.
    Civil,
    /// Twelve degrees below.
    Nautical,
    /// Eighteen degrees below.
    Astronomical,
}

impl Horizon {
    pub fn solar(self) -> SolarHorizon {
        match self {
            Horizon::SunriseSunset => SolarHorizon::SunriseSunset,
            Horizon::Civil => SolarHorizon::CivilTwilight,
            Horizon::Nautical => SolarHorizon::NauticalTwilight,
            Horizon::Astronomical => SolarHorizon::AstronomicalTwilight,
        }
    }

    /// The sun's elevation at this horizon, in degrees.
    pub fn elevation(self) -> f64 {
        self.solar().elevation_angle()
    }
}

impl FromStr for Horizon {
    type Err = UnknownHorizon;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "sunrise-sunset" => Ok(Horizon::SunriseSunset),
            "civil" => Ok(Horizon::Civil),
            "nautical" => Ok(Horizon::Nautical),
            "astronomical" => Ok(Horizon::Astronomical),
            _ => Err(UnknownHorizon(value.to_owned())),
        }
    }
}

#[derive(Debug, Error)]
#[error(
    "'{0}' is not a sun event; expected sunrise, sunset, noon, civil-dawn, civil-dusk, nautical-dawn, nautical-dusk, astronomical-dawn or astronomical-dusk"
)]
pub struct UnknownEvent(String);

/// A moment the sun comes round to once a day, or not at all in some seasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occurrence {
    /// The sun crossing a horizon on its way up.
    Rise(Horizon),
    /// The sun crossing a horizon on its way down.
    Set(Horizon),
    /// The sun at its highest.
    Noon,
}

impl FromStr for Occurrence {
    type Err = UnknownEvent;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let occurrence = match value {
            "sunrise" => Occurrence::Rise(Horizon::SunriseSunset),
            "sunset" => Occurrence::Set(Horizon::SunriseSunset),
            "noon" => Occurrence::Noon,
            "civil-dawn" => Occurrence::Rise(Horizon::Civil),
            "civil-dusk" => Occurrence::Set(Horizon::Civil),
            "nautical-dawn" => Occurrence::Rise(Horizon::Nautical),
            "nautical-dusk" => Occurrence::Set(Horizon::Nautical),
            "astronomical-dawn" => Occurrence::Rise(Horizon::Astronomical),
            "astronomical-dusk" => Occurrence::Set(Horizon::Astronomical),
            _ => return Err(UnknownEvent(value.to_owned())),
        };

        Ok(occurrence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_every_event_it_names() {
        for (name, expected) in [
            ("sunrise", Occurrence::Rise(Horizon::SunriseSunset)),
            ("sunset", Occurrence::Set(Horizon::SunriseSunset)),
            ("noon", Occurrence::Noon),
            ("civil-dawn", Occurrence::Rise(Horizon::Civil)),
            ("civil-dusk", Occurrence::Set(Horizon::Civil)),
            ("nautical-dawn", Occurrence::Rise(Horizon::Nautical)),
            ("nautical-dusk", Occurrence::Set(Horizon::Nautical)),
            ("astronomical-dawn", Occurrence::Rise(Horizon::Astronomical)),
            ("astronomical-dusk", Occurrence::Set(Horizon::Astronomical)),
        ] {
            assert_eq!(name.parse::<Occurrence>().unwrap(), expected, "{name}");
        }
    }

    #[test]
    fn it_refuses_an_event_it_does_not_name() {
        let error = "sunsett".parse::<Occurrence>().unwrap_err().to_string();
        assert!(error.starts_with("'sunsett' is not a sun event"), "{error}");
    }

    #[test]
    fn it_reads_every_horizon_it_names() {
        for (name, expected) in [
            ("sunrise-sunset", Horizon::SunriseSunset),
            ("civil", Horizon::Civil),
            ("nautical", Horizon::Nautical),
            ("astronomical", Horizon::Astronomical),
        ] {
            assert_eq!(name.parse::<Horizon>().unwrap(), expected, "{name}");
        }

        assert!("dusk".parse::<Horizon>().is_err());
    }
}
