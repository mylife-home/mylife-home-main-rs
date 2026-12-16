/// The kind of weather, coarse enough to pick an icon by.
///
/// The plugins declare it as `enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Cloudy,
    Drizzle,
    Fog,
    PartlyCloudy,
    Rain,
    Snow,
    Thunderstorm,
    Unknown,
}

impl Weather {
    #[allow(dead_code, reason = "lists the variants for the tests")]
    pub const ALL: [Weather; 9] = [
        Weather::Clear,
        Weather::Cloudy,
        Weather::Drizzle,
        Weather::Fog,
        Weather::PartlyCloudy,
        Weather::Rain,
        Weather::Snow,
        Weather::Thunderstorm,
        Weather::Unknown,
    ];

    /// Groups a WMO weather code, as open-meteo gives it.
    pub fn from_wmo(code: Option<i64>) -> Self {
        match code {
            Some(0 | 1) => Weather::Clear,
            Some(2) => Weather::PartlyCloudy,
            Some(3) => Weather::Cloudy,
            Some(45 | 48) => Weather::Fog,
            Some(51..=57) => Weather::Drizzle,
            Some(61..=67 | 80..=82) => Weather::Rain,
            Some(71..=77 | 85 | 86) => Weather::Snow,
            Some(95 | 96 | 99) => Weather::Thunderstorm,
            _ => Weather::Unknown,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Weather::Clear => "clear",
            Weather::Cloudy => "cloudy",
            Weather::Drizzle => "drizzle",
            Weather::Fog => "fog",
            Weather::PartlyCloudy => "partly-cloudy",
            Weather::Rain => "rain",
            Weather::Snow => "snow",
            Weather::Thunderstorm => "thunderstorm",
            Weather::Unknown => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_groups_the_wmo_codes() {
        assert_eq!(Weather::from_wmo(Some(1)), Weather::Clear);
        assert_eq!(Weather::from_wmo(Some(2)), Weather::PartlyCloudy);
        assert_eq!(Weather::from_wmo(Some(48)), Weather::Fog);
        assert_eq!(Weather::from_wmo(Some(56)), Weather::Drizzle);
        assert_eq!(Weather::from_wmo(Some(81)), Weather::Rain);
        assert_eq!(Weather::from_wmo(Some(86)), Weather::Snow);
        assert_eq!(Weather::from_wmo(Some(99)), Weather::Thunderstorm);
        assert_eq!(Weather::from_wmo(Some(4)), Weather::Unknown);
        assert_eq!(Weather::from_wmo(None), Weather::Unknown);
    }

    #[test]
    fn its_names_are_the_declared_enum() {
        let names: Vec<_> = Weather::ALL
            .iter()
            .map(|weather| weather.as_str())
            .collect();

        assert_eq!(
            format!("enum{{{}}}", names.join(",")),
            "enum{clear,cloudy,drizzle,fog,partly-cloudy,rain,snow,thunderstorm,unknown}"
        );
    }
}
