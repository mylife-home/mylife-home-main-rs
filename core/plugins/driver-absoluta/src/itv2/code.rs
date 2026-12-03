//! The command numbers this driver speaks.

use std::fmt;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("command {0} is not one this driver speaks")]
pub struct UnknownCode(pub u16);

/// Declares the commands, with whether each carries an application sequence
/// number of its own just behind the command number.
macro_rules! codes {
    ($($(#[$doc:meta])* $variant:ident = $code:literal, $sequenced:literal;)*) => {
        /// A command number.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum Code {
            $($(#[$doc])* $variant = $code,)*
        }

        impl Code {
            /// The number carried on the wire.
            pub fn number(self) -> u16 {
                self as u16
            }

            /// The name this command goes by in the reference client.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($variant),)*
                }
            }

            /// Whether an application sequence number follows the command
            /// number, which is how an answer is paired with what asked for
            /// it.
            pub fn is_sequenced(self) -> bool {
                match self {
                    $(Self::$variant => $sequenced,)*
                }
            }
        }

        impl fmt::Display for Code {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        impl TryFrom<u16> for Code {
            type Error = UnknownCode;

            fn try_from(number: u16) -> Result<Self, UnknownCode> {
                match number {
                    $($code => Ok(Self::$variant),)*
                    number => Err(UnknownCode(number)),
                }
            }
        }
    };
}

codes! {
    /// A partition has started its exit delay.
    ExitDelayNotification = 560, false;
    /// A partition was armed or disarmed.
    ArmingDisarmingNotification = 562, false;
    /// A zone opened or closed.
    ZoneStatusChangeNotification = 578, false;
    /// Raises the session to an access level, with the access code.
    EnterAccessLevel = 1024, true;
    /// Someone entered or left an access level at a keypad.
    AccessLevelLeadInOut = 1026, false;
    /// The panel refused a command outright.
    Error = 1281, false;
    /// The answer to a sequenced command.
    Response = 1282, false;
    /// Keeps the session alive.
    Poll = 1536, false;
    /// Opens a session, sent by both sides.
    OpenSession = 1546, true;
    /// Closes a session.
    EndSession = 1547, false;
    /// Software version, exchanged by both sides.
    SoftwareVersion = 1549, false;
    /// Identifies the client, sent by both sides.
    RequestAccess = 1550, true;
    /// How many zones, partitions and users the panel has.
    SystemCapabilities = 1555, false;
    /// Reads a block of configuration.
    SectionRead = 1825, true;
    /// Which zones belong to a partition.
    ZoneAssignmentConfiguration = 1904, false;
    /// A configuration option, which is how labels are read.
    Configuration = 1905, false;
    /// Which partitions exist.
    PartitionAssignmentConfiguration = 1906, false;
    /// Asks for something, wrapping the command number asked for.
    Request = 2048, true;
    /// The state of a run of zones.
    ZoneStatus = 2065, false;
    /// The state of a run of partitions.
    PartitionStatus = 2066, false;
    /// Something is wrong with a device.
    TroubleDetailNotification = 2083, false;
    /// A user did something at a keypad.
    UserActivity = 2322, true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_numbers_the_panel_uses() {
        assert_eq!(Code::try_from(1546), Ok(Code::OpenSession));
        assert_eq!(Code::try_from(2066), Ok(Code::PartitionStatus));
        assert_eq!(Code::OpenSession.number(), 1546);
    }

    #[test]
    fn is_printed_by_name() {
        assert_eq!(Code::OpenSession.to_string(), "OpenSession");
        assert_eq!(Code::PartitionStatus.to_string(), "PartitionStatus");
    }

    #[test]
    fn refuses_a_number_it_does_not_know() {
        assert_eq!(Code::try_from(544), Err(UnknownCode(544)));
    }

    #[test]
    fn knows_which_commands_carry_a_sequence_number() {
        assert!(Code::OpenSession.is_sequenced());
        assert!(Code::Request.is_sequenced());
        assert!(!Code::Response.is_sequenced());
        assert!(!Code::PartitionStatus.is_sequenced());
    }

    #[test]
    fn round_trips_every_command() {
        for number in 0..=u16::MAX {
            if let Ok(code) = Code::try_from(number) {
                assert_eq!(code.number(), number);
            }
        }
    }
}
