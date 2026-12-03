use super::reader::Reader;
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// The Name field is 64 bytes, table 120.
const NAME_WIDTH: usize = 64;

/// AliasArray is 20 bytes holding up to five entries of four, table 120.
const MAX_ALIASES: usize = 5;

/// An actuator can answer to more than one address, table 120.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub id: u16,
    pub value: u16,
}

/// Asks for every node. Each one arrives as a
/// [`GetAllNodesInformationNtf`], and
/// [`GetAllNodesInformationFinishedNtf`] follows the last, section 8.3.10.
#[derive(Debug, Clone, Default)]
pub struct GetAllNodesInformationReq;

impl Request for GetAllNodesInformationReq {
    type Confirm = GetAllNodesInformationCfm;

    const COMMAND: Command = Command::GetAllNodesInformationReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAllNodesInformationCfm {
    /// False when the system table is empty, table 119.
    pub accepted: bool,
    pub total_nodes: u8,
}

impl Confirm for GetAllNodesInformationCfm {
    const COMMAND: Command = Command::GetAllNodesInformationCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let status = reader.u8()?;
        let accepted = match status {
            0 => true,
            1 => false,
            value => {
                return Err(MessageError::BadValue {
                    command: Self::COMMAND,
                    field: "Status",
                    value,
                });
            }
        };

        let confirm = Self {
            accepted,
            total_nodes: reader.u8()?,
        };

        reader.finish()?;

        Ok(confirm)
    }
}

/// One node, laid out by table 120.
///
/// Fields the driver does not interpret are carried as the specification
/// types them, so the layout stays the width the table gives and a wrong
/// width cannot shift the fields behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAllNodesInformationNtf {
    pub node_id: u8,
    pub order: u16,
    pub placement: u8,
    pub name: String,
    pub velocity: u8,
    pub node_type_sub_type: u16,
    pub product_group: u8,
    pub product_type: u8,
    pub node_variation: u8,
    pub power_mode: u8,
    pub build_number: u8,
    pub serial_number: [u8; 8],
    pub state: u8,
    pub current_position: u16,
    pub target: u16,
    /// FP1 to FP4 of table 120, in order.
    pub functional_parameters: [u16; 4],
    pub remaining_time: u16,
    pub timestamp: u32,
    pub aliases: Vec<Alias>,
}

impl GetAllNodesInformationNtf {
    pub const COMMAND: Command = Command::GetAllNodesInformationNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let node_id = reader.u8()?;
        let order = reader.u16()?;
        let placement = reader.u8()?;
        let name = reader.text(NAME_WIDTH)?;
        let velocity = reader.u8()?;
        let node_type_sub_type = reader.u16()?;
        let product_group = reader.u8()?;
        let product_type = reader.u8()?;
        let node_variation = reader.u8()?;
        let power_mode = reader.u8()?;
        let build_number = reader.u8()?;
        let serial_number = reader.array()?;
        let state = reader.u8()?;
        let current_position = reader.u16()?;
        let target = reader.u16()?;
        let functional_parameters = [reader.u16()?, reader.u16()?, reader.u16()?, reader.u16()?];
        let remaining_time = reader.u16()?;
        let timestamp = reader.u32()?;

        let count = reader.u8()?;
        if count as usize > MAX_ALIASES {
            return Err(MessageError::BadValue {
                command: Self::COMMAND,
                field: "NbrOfAlias",
                value: count,
            });
        }

        // The array is always its full width, whatever the count says.
        let array: [u8; MAX_ALIASES * 4] = reader.array()?;
        let aliases = array
            .chunks_exact(4)
            .take(count as usize)
            .map(|entry| Alias {
                id: u16::from_be_bytes([entry[0], entry[1]]),
                value: u16::from_be_bytes([entry[2], entry[3]]),
            })
            .collect();

        reader.finish()?;

        Ok(Self {
            node_id,
            order,
            placement,
            name,
            velocity,
            node_type_sub_type,
            product_group,
            product_type,
            node_variation,
            power_mode,
            build_number,
            serial_number,
            state,
            current_position,
            target,
            functional_parameters,
            remaining_time,
            timestamp,
            aliases,
        })
    }
}

/// Sent after the last node, section 8.3.13.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetAllNodesInformationFinishedNtf;

impl GetAllNodesInformationFinishedNtf {
    pub const COMMAND: Command = Command::GetAllNodesInformationFinishedNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        Reader::new(Self::COMMAND, data).finish()?;

        Ok(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The frame of table 120, with each field set to something that would
    /// land in a neighbour if the layout slipped.
    fn node_frame() -> Vec<u8> {
        let mut data = vec![0; 124];

        data[0] = 7; // NodeID
        data[1..3].copy_from_slice(&11u16.to_be_bytes()); // Order
        data[3] = 2; // Placement
        data[4..8].copy_from_slice(b"bed\0"); // Name, zero padded to 64
        data[68] = 3; // Velocity
        data[69..71].copy_from_slice(&0x0101u16.to_be_bytes()); // NodeTypeSubType
        data[71] = 14; // ProductGroup
        data[72] = 23; // ProductType
        data[73] = 1; // NodeVariation
        data[74] = 2; // PowerMode
        data[75] = 42; // BuildNumber
        data[76..84].copy_from_slice(&[9, 8, 7, 6, 5, 4, 3, 2]); // SerialNumber
        data[84] = 5; // State
        data[85..87].copy_from_slice(&0xC000u16.to_be_bytes()); // CurrentPosition
        data[87..89].copy_from_slice(&0x0000u16.to_be_bytes()); // Target
        data[89..91].copy_from_slice(&1u16.to_be_bytes()); // FP1
        data[91..93].copy_from_slice(&2u16.to_be_bytes()); // FP2
        data[93..95].copy_from_slice(&3u16.to_be_bytes()); // FP3
        data[95..97].copy_from_slice(&4u16.to_be_bytes()); // FP4
        data[97..99].copy_from_slice(&30u16.to_be_bytes()); // RemainingTime
        data[99..103].copy_from_slice(&1_600_000_000u32.to_be_bytes()); // TimeStamp
        data[103] = 1; // NbrOfAlias
        data[104..106].copy_from_slice(&0xD803u16.to_be_bytes()); // alias id
        data[106..108].copy_from_slice(&0xBA00u16.to_be_bytes()); // alias value

        data
    }

    #[test]
    fn reads_every_field_at_the_offset_the_table_gives() {
        let node = GetAllNodesInformationNtf::read(&node_frame()).unwrap();

        assert_eq!(node.node_id, 7);
        assert_eq!(node.order, 11);
        assert_eq!(node.placement, 2);
        assert_eq!(node.name, "bed");
        assert_eq!(node.velocity, 3);
        assert_eq!(node.node_type_sub_type, 0x0101);
        assert_eq!(node.product_group, 14);
        assert_eq!(node.product_type, 23);
        assert_eq!(node.node_variation, 1);
        assert_eq!(node.power_mode, 2);
        assert_eq!(node.build_number, 42);
        assert_eq!(node.serial_number, [9, 8, 7, 6, 5, 4, 3, 2]);
        assert_eq!(node.state, 5);
        assert_eq!(node.current_position, 0xC000);
        assert_eq!(node.target, 0);
        assert_eq!(node.functional_parameters, [1, 2, 3, 4]);
        assert_eq!(node.remaining_time, 30);
        assert_eq!(node.timestamp, 1_600_000_000);
        assert_eq!(
            node.aliases,
            vec![Alias {
                id: 0xD803,
                value: 0xBA00
            }]
        );
    }

    #[test]
    fn rejects_a_frame_that_is_not_the_width_of_the_table() {
        let mut data = node_frame();
        data.push(0);

        assert!(matches!(
            GetAllNodesInformationNtf::read(&data),
            Err(MessageError::Trailing { .. })
        ));
    }

    #[test]
    fn keeps_only_the_aliases_the_count_claims() {
        let mut data = node_frame();
        data[103] = 0;

        assert!(
            GetAllNodesInformationNtf::read(&data)
                .unwrap()
                .aliases
                .is_empty()
        );
    }

    #[test]
    fn rejects_more_aliases_than_the_array_holds() {
        let mut data = node_frame();
        data[103] = 6;

        assert!(matches!(
            GetAllNodesInformationNtf::read(&data),
            Err(MessageError::BadValue {
                field: "NbrOfAlias",
                ..
            })
        ));
    }

    #[test]
    fn reads_the_confirm() {
        let confirm = GetAllNodesInformationCfm::read(&[0, 4]).unwrap();

        assert!(confirm.accepted);
        assert_eq!(confirm.total_nodes, 4);
    }

    #[test]
    fn reads_a_confirm_refusing_an_empty_system_table() {
        assert!(!GetAllNodesInformationCfm::read(&[1, 0]).unwrap().accepted);
    }

    #[test]
    fn reads_the_finished_notification() {
        assert!(GetAllNodesInformationFinishedNtf::read(&[]).is_ok());
        assert!(GetAllNodesInformationFinishedNtf::read(&[0]).is_err());
    }
}
