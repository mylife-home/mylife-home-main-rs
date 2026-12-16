use thiserror::Error;

#[derive(Debug, Error)]
pub enum BadCoordinates {
    #[error("latitude {0} is not between -90 and 90")]
    Latitude(f64),

    #[error("longitude {0} is not between -180 and 180")]
    Longitude(f64),
}

/// A point on the globe, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinates {
    latitude: f64,
    longitude: f64,
}

impl Coordinates {
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, BadCoordinates> {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(BadCoordinates::Latitude(latitude));
        }

        if !(-180.0..=180.0).contains(&longitude) {
            return Err(BadCoordinates::Longitude(longitude));
        }

        Ok(Self {
            latitude,
            longitude,
        })
    }

    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    pub fn longitude(&self) -> f64 {
        self.longitude
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_takes_a_point_on_the_globe() {
        let coordinates = Coordinates::new(48.86, 2.35).unwrap();

        assert_eq!(coordinates.latitude(), 48.86);
        assert_eq!(coordinates.longitude(), 2.35);
    }

    #[test]
    fn it_refuses_a_point_off_the_globe() {
        assert!(matches!(
            Coordinates::new(91.0, 2.35),
            Err(BadCoordinates::Latitude(_))
        ));
        assert!(matches!(
            Coordinates::new(48.86, -180.5),
            Err(BadCoordinates::Longitude(_))
        ));
        assert!(Coordinates::new(f64::NAN, 2.35).is_err());
    }
}
