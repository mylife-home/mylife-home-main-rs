//! Standard parameter values, appendix 1.

/// 100 percent is 51200, section 13.1.
const FULL: u16 = 0xC800;

/// A value written to or read from a node parameter, table 275.
///
/// The range below [`FULL`] is a position. Everything above it is an access
/// method that says what to do rather than where to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainParameter {
    /// A position from 0 to 100 percent, section 13.1. Zero is fully open and
    /// 100 fully closed, which is the gateway's orientation, not a shutter
    /// component's.
    Percent(u8),

    /// The parameter's target value, section 13.3.
    Target,

    /// The parameter's current value, which stops a movement where it is,
    /// section 13.4.
    Current,

    /// The parameter's default value, section 13.5.
    Default,

    /// Leaves the parameter alone, section 13.6.
    Ignore,

    /// A value in a range this driver does not use, such as Percent+-.
    Other(u16),
}

impl MainParameter {
    /// The value carried on the wire.
    pub fn code(self) -> u16 {
        match self {
            // 51200 divides by 100 exactly, so a percentage is not rounded.
            Self::Percent(percent) => u32::from(percent.min(100)) as u16 * (FULL / 100),
            Self::Target => 0xD100,
            Self::Current => 0xD200,
            Self::Default => 0xD300,
            Self::Ignore => 0xD400,
            Self::Other(value) => value,
        }
    }

    /// Reads a value the gateway reported.
    pub fn from_code(value: u16) -> Self {
        match value {
            // Truncated, as a position rarely lands on a whole percent.
            value if value <= FULL => {
                Self::Percent((u32::from(value) * 100 / u32::from(FULL)) as u8)
            }
            0xD100 => Self::Target,
            0xD200 => Self::Current,
            0xD300 => Self::Default,
            0xD400 => Self::Ignore,
            value => Self::Other(value),
        }
    }

    /// The position this holds, if it holds one at all.
    pub fn percent(self) -> Option<u8> {
        match self {
            Self::Percent(percent) => Some(percent),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_ends_of_the_range() {
        assert_eq!(MainParameter::Percent(0).code(), 0x0000);
        assert_eq!(MainParameter::Percent(100).code(), 0xC800);
    }

    #[test]
    fn encodes_a_percentage_without_rounding() {
        assert_eq!(MainParameter::Percent(50).code(), 0xC800 / 2);
        assert_eq!(MainParameter::Percent(1).code(), 512);
    }

    #[test]
    fn holds_a_percentage_above_the_range_to_the_top() {
        assert_eq!(MainParameter::Percent(200).code(), 0xC800);
    }

    #[test]
    fn round_trips_every_percentage() {
        for percent in 0..=100u8 {
            let value = MainParameter::Percent(percent);
            assert_eq!(MainParameter::from_code(value.code()), value);
        }
    }

    #[test]
    fn reads_the_access_methods() {
        assert_eq!(MainParameter::from_code(0xD100), MainParameter::Target);
        assert_eq!(MainParameter::from_code(0xD200), MainParameter::Current);
        assert_eq!(MainParameter::from_code(0xD300), MainParameter::Default);
        assert_eq!(MainParameter::from_code(0xD400), MainParameter::Ignore);
    }

    #[test]
    fn reads_a_range_the_driver_does_not_use() {
        // Percent+- lives between the positions and the access methods.
        assert_eq!(
            MainParameter::from_code(0xC900),
            MainParameter::Other(0xC900)
        );
        assert_eq!(MainParameter::from_code(0xC900).percent(), None);
    }

    #[test]
    fn reports_a_position_only_for_a_position() {
        assert_eq!(MainParameter::from_code(0xC800).percent(), Some(100));
        assert_eq!(MainParameter::Current.percent(), None);
    }
}
