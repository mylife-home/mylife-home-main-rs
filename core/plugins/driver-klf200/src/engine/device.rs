use crate::gateway::{ActuatorType, MainParameter};

/// An actuator the gateway knows about.
///
/// Components find one by the name entered on the gateway, so the name is
/// what identifies a device to a configuration while the index is what
/// identifies it on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub index: u8,
    pub name: String,
    pub address: u32,
    pub actuator_type: ActuatorType,
}

/// Where a device is, in the orientation a component reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceState {
    pub index: u8,
    /// Zero closed, 100 open.
    pub position: u8,
}

/// Reads a gateway position as a component's.
///
/// The gateway's main parameter runs zero fully open to 100 fully closed,
/// section 13.1, while a shutter component reads zero closed and 100 open, so
/// the two are mirrored. A value that is an access method rather than a
/// position has no component equivalent.
pub fn position_from_gateway(value: MainParameter) -> Option<u8> {
    value.percent().map(|percent| 100 - percent)
}

/// Writes a component's position as a gateway one.
pub fn position_to_gateway(position: u8) -> MainParameter {
    MainParameter::Percent(100 - position.min(100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_the_ends_of_the_range() {
        // Fully open on the gateway reads as fully open to a component.
        assert_eq!(position_from_gateway(MainParameter::Percent(0)), Some(100));
        assert_eq!(position_from_gateway(MainParameter::Percent(100)), Some(0));

        assert_eq!(position_to_gateway(100), MainParameter::Percent(0));
        assert_eq!(position_to_gateway(0), MainParameter::Percent(100));
    }

    #[test]
    fn round_trips_every_position() {
        for position in 0..=100u8 {
            assert_eq!(
                position_from_gateway(position_to_gateway(position)),
                Some(position)
            );
        }
    }

    #[test]
    fn has_no_position_for_an_access_method() {
        assert_eq!(position_from_gateway(MainParameter::Current), None);
        assert_eq!(position_from_gateway(MainParameter::Ignore), None);
    }

    #[test]
    fn holds_a_position_above_the_range_to_the_top() {
        assert_eq!(position_to_gateway(200), MainParameter::Percent(0));
    }
}
