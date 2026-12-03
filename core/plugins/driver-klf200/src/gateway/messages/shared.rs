//! Values that several command sets share.

/// Declares an enum over the values of a specification table, with a variant
/// carrying anything the table does not define. A reserved value is reported
/// rather than refused: it comes from the hardware, and the frame around it
/// is still worth reading.
macro_rules! table_enum {
    (
        $(#[$outer:meta])*
        $name:ident from $repr:ty, other as $other:ident {
            $($(#[$inner:meta])* $variant:ident = $value:literal,)*
        }
    ) => {
        $(#[$outer])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($(#[$inner])* $variant,)*
            $other($repr),
        }

        impl From<$repr> for $name {
            fn from(value: $repr) -> Self {
                match value {
                    $($value => Self::$variant,)*
                    value => Self::$other(value),
                }
            }
        }

        impl $name {
            /// The value this carries on the wire.
            ///
            /// Every table can be written as well as read, though the driver
            /// only writes some of them.
            #[allow(dead_code, reason = "the read-only tables are never written")]
            pub fn code(self) -> $repr {
                match self {
                    $(Self::$variant => $value,)*
                    Self::$other(value) => value,
                }
            }
        }
    };
}

table_enum! {
    /// Which parameter a value belongs to, table 175.
    NodeParameter from u8, other as Reserved {
        /// The main parameter, which for a shutter is its position.
        Main = 0x00,
        Functional1 = 0x01,
        Functional2 = 0x02,
        Functional3 = 0x03,
        Functional4 = 0x04,
        Functional5 = 0x05,
        Functional6 = 0x06,
        Functional7 = 0x07,
        Functional8 = 0x08,
        Functional9 = 0x09,
        Functional10 = 0x0A,
        Functional11 = 0x0B,
        Functional12 = 0x0C,
        Functional13 = 0x0D,
        Functional14 = 0x0E,
        Functional15 = 0x0F,
        Functional16 = 0x10,
        NotUsed = 0xFF,
    }
}

table_enum! {
    /// What set a node moving, tables 174 and 190.
    ///
    /// The two tables disagree: the run status notification numbers an unknown
    /// originator 0xFF and does not list a local user, while the status
    /// request notification numbers it 13 and lists a local user as 0. Both
    /// are accepted here, because both arrive on the same connection.
    StatusOwner from u8, other as Reserved {
        LocalUser = 0x00,
        User = 0x01,
        Rain = 0x02,
        Timer = 0x03,
        Ups = 0x05,
        Program = 0x08,
        Wind = 0x09,
        Myself = 0x0A,
        AutomaticCycle = 0x0B,
        Emergency = 0x0C,
        /// Table 190's unknown originator.
        UnknownOriginator = 0x0D,
        /// Table 174's unknown originator.
        UnknownOwner = 0xFF,
    }
}

table_enum! {
    /// How far a node got, table 176.
    RunStatus from u8, other as Reserved {
        Completed = 0,
        Failed = 1,
        Active = 2,
    }
}

table_enum! {
    /// Why a node is where it is, table 177.
    StatusReply from u8, other as Reserved {
        Unknown = 0x00,
        CommandCompletedOk = 0x01,
        NoContact = 0x02,
        ManuallyOperated = 0x03,
        Blocked = 0x04,
        WrongSystemKey = 0x05,
        PriorityLevelLocked = 0x06,
        ReachedWrongPosition = 0x07,
        ErrorDuringExecution = 0x08,
        NoExecution = 0x09,
        Calibrating = 0x0A,
        PowerConsumptionTooHigh = 0x0B,
        PowerConsumptionTooLow = 0x0C,
        LockPositionOpen = 0x0D,
        MotionTimeTooLong = 0x0E,
        ThermalProtection = 0x0F,
        ProductNotOperational = 0x10,
        FilterMaintenanceNeeded = 0x11,
        BatteryLevel = 0x12,
        TargetModified = 0x13,
        ModeNotImplemented = 0x14,
        CommandIncompatibleToMovement = 0x15,
        UserAction = 0x16,
        DeadBoltError = 0x17,
        AutomaticCycleEngaged = 0x18,
        WrongLoadConnected = 0x19,
        ColourNotReachable = 0x1A,
        TargetNotReachable = 0x1B,
        BadIndexReceived = 0x1C,
        CommandOverruled = 0x1D,
        NodeWaitingForPower = 0x1E,
        InformationCode = 0xDF,
        ParameterLimited = 0xE0,
        LimitationByLocalUser = 0xE1,
        LimitationByUser = 0xE2,
        LimitationByRain = 0xE3,
        LimitationByTimer = 0xE4,
        LimitationByUps = 0xE6,
        LimitationByUnknownDevice = 0xE7,
        LimitationBySaac = 0xEA,
        LimitationByWind = 0xEB,
        LimitationByMyself = 0xEC,
        LimitationByAutomaticCycle = 0xED,
        LimitationByEmergency = 0xEE,
    }
}

table_enum! {
    /// Who is asking a node to move, table 164.
    CommandOriginator from u8, other as Reserved {
        User = 1,
        Rain = 2,
        Timer = 3,
        Ups = 5,
        /// Stand alone automatic controls.
        Saac = 8,
        Wind = 9,
        LoadShedding = 11,
        LocalLight = 12,
        UnspecificEnvironmentSensor = 13,
        Emergency = 255,
    }
}

/// How urgent an activation is, table 165. Levels 0 and 1 are protection, 2
/// and 3 user, 4 to 7 comfort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriorityLevel(u8);

impl PriorityLevel {
    /// The level a remote control uses, and the one an ordinary activation
    /// from this driver should use.
    pub const USER: Self = Self(3);

    pub fn code(self) -> u8 {
        self.0
    }
}

/// The priority lock that ends an activation frame, tables 163 and 169.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriorityLock {
    pub enabled: bool,
    /// Two bits per level for levels 0 to 3, table 169.
    pub levels_0_3: u8,
    /// Two bits per level for levels 4 to 7, table 169.
    pub levels_4_7: u8,
    /// Zero is 30 seconds, each step adds 30, and 255 is unlimited,
    /// table 170.
    pub lock_time: u8,
}

impl Default for PriorityLock {
    /// Takes no new lock, which is what an ordinary activation does. The
    /// gateway ignores the remaining fields when the lock is off.
    fn default() -> Self {
        Self {
            enabled: false,
            levels_0_3: 0,
            levels_4_7: 0,
            lock_time: 255,
        }
    }
}

impl PriorityLock {
    /// The four bytes that close an activation frame.
    pub fn write(&self, data: &mut Vec<u8>) {
        data.push(u8::from(self.enabled));
        data.push(self.levels_0_3);
        data.push(self.levels_4_7);
        data.push(self.lock_time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_values_its_table_defines() {
        assert_eq!(RunStatus::from(0), RunStatus::Completed);
        assert_eq!(StatusReply::from(0x1D), StatusReply::CommandOverruled);
        assert_eq!(NodeParameter::from(0), NodeParameter::Main);
    }

    #[test]
    fn carries_a_value_its_table_leaves_out() {
        assert_eq!(RunStatus::from(9), RunStatus::Reserved(9));
        assert_eq!(StatusReply::from(0x7F), StatusReply::Reserved(0x7F));
    }

    #[test]
    fn accepts_both_spellings_of_an_unknown_originator() {
        assert_eq!(StatusOwner::from(0x0D), StatusOwner::UnknownOriginator);
        assert_eq!(StatusOwner::from(0xFF), StatusOwner::UnknownOwner);
    }

    #[test]
    fn round_trips_through_its_wire_value() {
        for value in [0u8, 1, 2, 0x1D, 0xEE, 0x7F] {
            assert_eq!(StatusReply::from(value).code(), value);
        }
    }

    #[test]
    fn writes_a_lock_that_takes_no_new_lock() {
        let mut data = Vec::new();
        PriorityLock::default().write(&mut data);

        assert_eq!(data, vec![0, 0, 0, 255]);
    }
}
