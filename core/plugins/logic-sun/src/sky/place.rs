use solar_positioning::Location;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BadPlace {
    #[error("latitude {0} is not between -90 and 90")]
    Latitude(f64),

    #[error("longitude {0} is not between -180 and 180")]
    Longitude(f64),
}

/// A point on Earth, in degrees: latitude positive north, longitude
/// positive east.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place(Location);

impl Place {
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, BadPlace> {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(BadPlace::Latitude(latitude));
        }

        if !(-180.0..=180.0).contains(&longitude) {
            return Err(BadPlace::Longitude(longitude));
        }

        Ok(Self(Location {
            latitude,
            longitude,
        }))
    }

    pub fn location(&self) -> Location {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_refuses_a_point_off_the_globe() {
        assert!(Place::new(48.86, 2.35).is_ok());
        assert!(Place::new(-90.0, 180.0).is_ok());

        assert!(matches!(Place::new(90.5, 0.0), Err(BadPlace::Latitude(_))));
        assert!(matches!(
            Place::new(0.0, -181.0),
            Err(BadPlace::Longitude(_))
        ));
    }
}
