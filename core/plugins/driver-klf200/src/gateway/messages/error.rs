use std::fmt;

use super::MessageError;
use crate::gateway::command::Command;

/// Why the gateway refused, table 43.
///
/// The listed numbers are not contiguous and firmware may use others, so an
/// unrecognised one is carried rather than rejected: an error frame is itself
/// the report of a problem and is worth surfacing whatever it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorNumber {
    NotFurtherDefined,
    UnknownCommand,
    FrameStructure,
    Busy,
    BadSystemTableIndex,
    NotAuthenticated,
    Unknown(u8),
}

impl From<u8> for ErrorNumber {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::NotFurtherDefined,
            1 => Self::UnknownCommand,
            2 => Self::FrameStructure,
            7 => Self::Busy,
            8 => Self::BadSystemTableIndex,
            12 => Self::NotAuthenticated,
            value => Self::Unknown(value),
        }
    }
}

impl fmt::Display for ErrorNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFurtherDefined => f.write_str("an error that is not further defined"),
            Self::UnknownCommand => f.write_str("unknown command, or not accepted in this state"),
            Self::FrameStructure => f.write_str("a malformed frame"),
            Self::Busy => f.write_str("busy, try again later"),
            Self::BadSystemTableIndex => f.write_str("a bad system table index"),
            Self::NotAuthenticated => f.write_str("not authenticated"),
            Self::Unknown(value) => write!(f, "error number {value}"),
        }
    }
}

/// The gateway reporting a problem. It may arrive in place of any expected
/// confirm, section 6.10.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorNtf {
    pub error: ErrorNumber,
}

impl ErrorNtf {
    pub const COMMAND: Command = Command::ErrorNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let [number] = data else {
            return Err(MessageError::BadLength {
                command: Self::COMMAND,
                expected: 1,
                actual: data.len(),
            });
        };

        Ok(Self {
            error: ErrorNumber::from(*number),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_defined_error_numbers() {
        assert_eq!(ErrorNtf::read(&[7]).unwrap().error, ErrorNumber::Busy);
        assert_eq!(
            ErrorNtf::read(&[12]).unwrap().error,
            ErrorNumber::NotAuthenticated
        );
    }

    #[test]
    fn carries_an_error_number_it_does_not_recognise() {
        assert_eq!(
            ErrorNtf::read(&[99]).unwrap().error,
            ErrorNumber::Unknown(99)
        );
    }

    #[test]
    fn rejects_a_frame_of_the_wrong_length() {
        assert_eq!(
            ErrorNtf::read(&[1, 2]),
            Err(MessageError::BadLength {
                command: Command::ErrorNtf,
                expected: 1,
                actual: 2,
            })
        );
    }
}
