use std::time::Duration;

use super::reader::Reader;
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// A notification carries at most ten objects, table 46.
const MAX_ENTRIES: u8 = 10;

/// What an actuator is, table 50.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActuatorType {
    VenetianBlind,
    RollerShutter,
    Awning,
    WindowOpener,
    GarageOpener,
    Light,
    GateOpener,
    RollingDoorOpener,
    Lock,
    Blind,
    Beacon,
    DualShutter,
    HeatingTemperatureInterface,
    OnOffSwitch,
    HorizontalAwning,
    ExternalVenetianBlind,
    LouvreBlind,
    CurtainTrack,
    VentilationPoint,
    ExteriorHeating,
    HeatPump,
    IntrusionAlarm,
    SwingingShutter,
    Reserved(u16),
}

impl From<u16> for ActuatorType {
    fn from(value: u16) -> Self {
        match value {
            1 => Self::VenetianBlind,
            2 => Self::RollerShutter,
            3 => Self::Awning,
            4 => Self::WindowOpener,
            5 => Self::GarageOpener,
            6 => Self::Light,
            7 => Self::GateOpener,
            8 => Self::RollingDoorOpener,
            9 => Self::Lock,
            10 => Self::Blind,
            12 => Self::Beacon,
            13 => Self::DualShutter,
            14 => Self::HeatingTemperatureInterface,
            15 => Self::OnOffSwitch,
            16 => Self::HorizontalAwning,
            17 => Self::ExternalVenetianBlind,
            18 => Self::LouvreBlind,
            19 => Self::CurtainTrack,
            20 => Self::VentilationPoint,
            21 => Self::ExteriorHeating,
            22 => Self::HeatPump,
            23 => Self::IntrusionAlarm,
            24 => Self::SwingingShutter,
            value => Self::Reserved(value),
        }
    }
}

/// Table 51.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSaveMode {
    AlwaysAlive,
    LowPower,
    Reserved(u8),
}

impl From<u8> for PowerSaveMode {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::AlwaysAlive,
            1 => Self::LowPower,
            value => Self::Reserved(value),
        }
    }
}

/// Who made the actuator, table 54.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoManufacturer {
    Velux,
    Somfy,
    Honeywell,
    Hormann,
    AssaAbloy,
    Niko,
    WindowMaster,
    Renson,
    Ciat,
    Secuyou,
    Overkiz,
    AtlanticGroup,
    Undefined(u8),
}

impl From<u8> for IoManufacturer {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Velux,
            2 => Self::Somfy,
            3 => Self::Honeywell,
            4 => Self::Hormann,
            5 => Self::AssaAbloy,
            6 => Self::Niko,
            7 => Self::WindowMaster,
            8 => Self::Renson,
            9 => Self::Ciat,
            10 => Self::Secuyou,
            11 => Self::Overkiz,
            12 => Self::AtlanticGroup,
            value => Self::Undefined(value),
        }
    }
}

/// One entry of the system table, table 48.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemTableObject {
    /// 0 to 203, section 7.1: actuators below 200, beacons from 201.
    pub index: u8,
    /// The node's three byte address, section 7.4.1.2.2.
    pub actuator_address: u32,
    pub actuator_type: ActuatorType,
    pub actuator_sub_type: u8,
    pub power_save_mode: PowerSaveMode,
    pub io_membership: bool,
    pub rf_support: bool,
    /// How long the node has to answer in, table 53.
    pub turnaround: Duration,
    pub io_manufacturer: IoManufacturer,
    pub backbone_reference: u32,
}

impl SystemTableObject {
    fn read(reader: &mut Reader<'_>) -> Result<Self, MessageError> {
        let index = reader.u8()?;
        let actuator_address = reader.u24()?;

        // Ten bits of type and six of sub type share two bytes, table 49.
        let kind = reader.u16()?;

        // Bits 0 and 1 are the power save mode, bit 2 io-membership, bit 3 RF
        // support and bits 6 and 7 the turnaround time, table 48.
        let flags = reader.u8()?;

        let turnaround = match flags >> 6 {
            0 => Duration::from_millis(5),
            1 => Duration::from_millis(10),
            2 => Duration::from_millis(20),
            _ => Duration::from_millis(40),
        };

        Ok(Self {
            index,
            actuator_address,
            actuator_type: ActuatorType::from(kind >> 6),
            actuator_sub_type: (kind & 0x3F) as u8,
            power_save_mode: PowerSaveMode::from(flags & 0b11),
            io_membership: flags & 0b100 != 0,
            rf_support: flags & 0b1000 != 0,
            turnaround,
            io_manufacturer: IoManufacturer::from(reader.u8()?),
            backbone_reference: reader.u24()?,
        })
    }
}

/// Asks for a copy of the system table, section 7.2. The confirm carries
/// nothing and the table follows in notifications.
#[derive(Debug, Clone, Default)]
pub struct CsGetSystemtableDataReq;

impl Request for CsGetSystemtableDataReq {
    type Confirm = CsGetSystemtableDataCfm;

    const COMMAND: Command = Command::CsGetSystemtableDataReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsGetSystemtableDataCfm;

impl Confirm for CsGetSystemtableDataCfm {
    const COMMAND: Command = Command::CsGetSystemtableDataCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        Reader::new(Self::COMMAND, data).finish()?;

        Ok(Self)
    }
}

/// Part of the system table, table 46.
///
/// The table arrives across as many of these as it takes. The run ends when
/// [`CsGetSystemtableDataNtf::remaining`] reaches zero: unlike the node
/// information, no separate command marks the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsGetSystemtableDataNtf {
    pub objects: Vec<SystemTableObject>,
    pub remaining: u8,
}

impl CsGetSystemtableDataNtf {
    pub const COMMAND: Command = Command::CsGetSystemtableDataNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let count = reader.u8()?;
        if count > MAX_ENTRIES {
            return Err(MessageError::BadValue {
                command: Self::COMMAND,
                field: "NumberOfEntry",
                value: count,
            });
        }

        let mut objects = Vec::with_capacity(count as usize);
        for _ in 0..count {
            objects.push(SystemTableObject::read(&mut reader)?);
        }

        let notification = Self {
            objects,
            remaining: reader.u8()?,
        };

        reader.finish()?;

        Ok(notification)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One object of table 48: a Somfy roller shutter with RF support.
    fn object() -> Vec<u8> {
        vec![
            4, // system table index
            0x01,
            0x02,
            0x03, // actuator address
            0x00,
            0x80,        // actuator type 2, sub type 0
            0b0000_1000, // RF support set, power save 0, no io-membership
            2,           // io-manufacturer: Somfy
            0x0A,
            0x0B,
            0x0C, // backbone reference
        ]
    }

    #[test]
    fn reads_an_object_field_by_field() {
        let mut data = vec![1];
        data.extend(object());
        data.push(0);

        let notification = CsGetSystemtableDataNtf::read(&data).unwrap();

        assert_eq!(notification.remaining, 0);

        let [object] = notification.objects.as_slice() else {
            panic!("expected one object");
        };

        assert_eq!(object.index, 4);
        assert_eq!(object.actuator_address, 0x010203);
        assert_eq!(object.actuator_type, ActuatorType::RollerShutter);
        assert_eq!(object.actuator_sub_type, 0);
        assert_eq!(object.io_manufacturer, IoManufacturer::Somfy);
        assert_eq!(object.backbone_reference, 0x0A0B0C);
    }

    #[test]
    fn reads_each_flag_from_its_own_bit() {
        let mut data = vec![1];
        data.extend(object());
        data.push(0);

        let object = &CsGetSystemtableDataNtf::read(&data).unwrap().objects[0];

        // Bit 3 alone is set, so RF support is on while the power save bits
        // are clear and io-membership is not claimed.
        assert!(object.rf_support);
        assert!(!object.io_membership);
        assert_eq!(object.power_save_mode, PowerSaveMode::AlwaysAlive);
        assert_eq!(object.turnaround, Duration::from_millis(5));
    }

    #[test]
    fn separates_power_save_from_rf_support() {
        let mut data = vec![1];
        let mut entry = object();
        entry[6] = 0b0000_0001; // power save low, RF support clear
        data.extend(entry);
        data.push(0);

        let object = &CsGetSystemtableDataNtf::read(&data).unwrap().objects[0];

        assert_eq!(object.power_save_mode, PowerSaveMode::LowPower);
        assert!(!object.rf_support);
    }

    #[test]
    fn reads_the_turnaround_time_from_the_top_two_bits() {
        for (bits, expected) in [(0, 5), (1, 10), (2, 20), (3, 40)] {
            let mut data = vec![1];
            let mut entry = object();
            entry[6] = bits << 6;
            data.extend(entry);
            data.push(0);

            let object = &CsGetSystemtableDataNtf::read(&data).unwrap().objects[0];

            assert_eq!(object.turnaround, Duration::from_millis(expected));
        }
    }

    #[test]
    fn reads_several_objects_and_the_remaining_count() {
        let mut data = vec![2];
        data.extend(object());
        data.extend(object());
        data.push(7);

        let notification = CsGetSystemtableDataNtf::read(&data).unwrap();

        assert_eq!(notification.objects.len(), 2);
        assert_eq!(notification.remaining, 7);
    }

    #[test]
    fn reads_an_empty_table() {
        let notification = CsGetSystemtableDataNtf::read(&[0, 0]).unwrap();

        assert!(notification.objects.is_empty());
        assert_eq!(notification.remaining, 0);
    }

    #[test]
    fn rejects_a_count_the_frame_does_not_carry() {
        let mut data = vec![2];
        data.extend(object());
        data.push(0);

        assert!(matches!(
            CsGetSystemtableDataNtf::read(&data),
            Err(MessageError::Truncated { .. })
        ));
    }

    #[test]
    fn rejects_more_entries_than_a_frame_may_hold() {
        assert!(matches!(
            CsGetSystemtableDataNtf::read(&[11, 0]),
            Err(MessageError::BadValue {
                field: "NumberOfEntry",
                ..
            })
        ));
    }

    #[test]
    fn reads_a_confirm_that_carries_nothing() {
        assert!(CsGetSystemtableDataCfm::read(&[]).is_ok());
        assert!(CsGetSystemtableDataCfm::read(&[0]).is_err());
    }
}
