use super::reader::Reader;
use super::shared::{CommandOriginator, NodeParameter, RunStatus, StatusOwner, StatusReply};
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// IndexArray is 20 bytes, table 185, so a request covers at most 20 nodes.
const INDEX_ARRAY: usize = 20;

/// What to ask the nodes for, table 186.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusType {
    TargetPosition,
    CurrentPosition,
    RemainingTime,
    MainInfo,
}

impl StatusType {
    fn from_code(command: Command, value: u8) -> Result<Self, MessageError> {
        match value {
            0 => Ok(Self::TargetPosition),
            1 => Ok(Self::CurrentPosition),
            2 => Ok(Self::RemainingTime),
            3 => Ok(Self::MainInfo),
            value => Err(MessageError::BadValue {
                command,
                field: "StatusType",
                value,
            }),
        }
    }

    fn code(self) -> u8 {
        match self {
            Self::TargetPosition => 0,
            Self::CurrentPosition => 1,
            Self::RemainingTime => 2,
            Self::MainInfo => 3,
        }
    }
}

/// Asks a set of nodes for their status, section 10.3.
///
/// The confirm only says the command handler took it. The status itself
/// follows as one notification per node, then a session finished
/// notification.
#[derive(Debug, Clone)]
pub struct StatusRequestReq {
    pub session_id: u16,
    /// The nodes to ask, 1 to 20 of them.
    pub nodes: Vec<u8>,
    pub status_type: StatusType,
    /// Which functional parameters to include, figure 16.
    ///
    /// Carried as the two bytes the frame holds rather than as a set of
    /// parameters: the driver asks only for main info, so nothing here
    /// exercises the bit order and it is not worth guessing at.
    pub functional_parameters: [u8; 2],
}

impl Request for StatusRequestReq {
    type Confirm = StatusRequestCfm;

    const COMMAND: Command = Command::StatusRequestReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        if self.nodes.is_empty() || self.nodes.len() > INDEX_ARRAY {
            return Err(MessageError::FieldTooLong {
                command: Self::COMMAND,
                field: "IndexArray",
                limit: INDEX_ARRAY,
                actual: self.nodes.len(),
            });
        }

        let mut data = Vec::with_capacity(26);

        data.extend_from_slice(&self.session_id.to_be_bytes());
        data.push(self.nodes.len() as u8);

        data.extend_from_slice(&self.nodes);
        data.resize(data.len() + INDEX_ARRAY - self.nodes.len(), 0);

        data.push(self.status_type.code());
        data.extend_from_slice(&self.functional_parameters);

        Ok(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRequestCfm {
    pub session_id: u16,
    /// Whether the command handler took the request, table 187.
    pub accepted: bool,
}

impl Confirm for StatusRequestCfm {
    const COMMAND: Command = Command::StatusRequestCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let session_id = reader.u16()?;
        let status = reader.u8()?;

        let accepted = match status {
            0 => false,
            1 => true,
            value => {
                return Err(MessageError::BadValue {
                    command: Self::COMMAND,
                    field: "Status",
                    value,
                });
            }
        };

        reader.finish()?;

        Ok(Self {
            session_id,
            accepted,
        })
    }
}

/// ParameterData holds 17 entries of three bytes, tables 188 and 191.
const PARAMETER_ENTRIES: u8 = 17;

/// One entry of ParameterData, table 191.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterStatus {
    pub parameter: NodeParameter,
    pub value: u16,
}

/// What the notification carries, which depends on the status type asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusDetail {
    /// Target position, current position or remaining time, one value per
    /// parameter asked about, table 188.
    Parameters {
        status_type: StatusType,
        values: Vec<ParameterStatus>,
    },

    /// Everything about the main parameter at once, table 189.
    MainInfo {
        target: u16,
        current: u16,
        remaining_seconds: u16,
        last_master_execution_address: u32,
        last_command_originator: CommandOriginator,
    },
}

/// One node's answer to a status request, tables 188 and 189.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRequestNtf {
    pub session_id: u16,
    pub owner: StatusOwner,
    pub node: u8,
    pub run_status: RunStatus,
    pub status_reply: StatusReply,
    pub detail: StatusDetail,
}

impl StatusRequestNtf {
    pub const COMMAND: Command = Command::StatusRequestNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let session_id = reader.u16()?;
        let owner = StatusOwner::from(reader.u8()?);
        let node = reader.u8()?;
        let run_status = RunStatus::from(reader.u8()?);
        let status_reply = StatusReply::from(reader.u8()?);

        // The status type decides which of the two layouts follows.
        let status_type = StatusType::from_code(Self::COMMAND, reader.u8()?)?;

        let detail = match status_type {
            StatusType::MainInfo => StatusDetail::MainInfo {
                target: reader.u16()?,
                current: reader.u16()?,
                remaining_seconds: reader.u16()?,
                last_master_execution_address: reader.u32()?,
                last_command_originator: CommandOriginator::from(reader.u8()?),
            },

            status_type => {
                let count = reader.u8()?;
                if count > PARAMETER_ENTRIES {
                    return Err(MessageError::BadValue {
                        command: Self::COMMAND,
                        field: "StatusCount",
                        value: count,
                    });
                }

                // The array is its full width whatever the count says.
                let mut values = Vec::with_capacity(count as usize);
                for entry in 0..PARAMETER_ENTRIES {
                    let parameter = NodeParameter::from(reader.u8()?);
                    let value = reader.u16()?;

                    if entry < count {
                        values.push(ParameterStatus { parameter, value });
                    }
                }

                StatusDetail::Parameters {
                    status_type,
                    values,
                }
            }
        };

        reader.finish()?;

        Ok(Self {
            session_id,
            owner,
            node,
            run_status,
            status_reply,
            detail,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(nodes: Vec<u8>) -> StatusRequestReq {
        StatusRequestReq {
            session_id: 0x1234,
            nodes,
            status_type: StatusType::MainInfo,
            functional_parameters: [0, 0],
        }
    }

    #[test]
    fn writes_the_frame_the_table_describes() {
        let data = request(vec![3, 9]).write().unwrap();

        assert_eq!(data.len(), 26);
        assert_eq!(&data[0..2], &0x1234u16.to_be_bytes());
        assert_eq!(data[2], 2);
        assert_eq!(&data[3..5], &[3, 9]);
        assert!(data[5..23].iter().all(|byte| *byte == 0));
        assert_eq!(data[23], 3);
        assert_eq!(&data[24..26], &[0, 0]);
    }

    #[test]
    fn fills_the_index_array_whatever_the_count() {
        let data = request((1..=20).collect()).write().unwrap();

        assert_eq!(data.len(), 26);
        assert_eq!(data[2], 20);
        assert_eq!(data[22], 20);
    }

    #[test]
    fn refuses_a_request_for_no_nodes() {
        assert!(matches!(
            request(Vec::new()).write(),
            Err(MessageError::FieldTooLong { .. })
        ));
    }

    #[test]
    fn refuses_more_nodes_than_the_array_holds() {
        assert!(matches!(
            request(vec![0; 21]).write(),
            Err(MessageError::FieldTooLong { .. })
        ));
    }

    #[test]
    fn writes_each_status_type_as_its_table_value() {
        for (status_type, code) in [
            (StatusType::TargetPosition, 0),
            (StatusType::CurrentPosition, 1),
            (StatusType::RemainingTime, 2),
            (StatusType::MainInfo, 3),
        ] {
            let mut request = request(vec![1]);
            request.status_type = status_type;

            assert_eq!(request.write().unwrap()[23], code);
        }
    }

    #[test]
    fn reads_an_accepted_confirm() {
        let confirm = StatusRequestCfm::read(&[0x12, 0x34, 1]).unwrap();

        assert_eq!(confirm.session_id, 0x1234);
        assert!(confirm.accepted);
    }

    #[test]
    fn reads_a_rejected_confirm() {
        assert!(!StatusRequestCfm::read(&[0, 1, 0]).unwrap().accepted);
    }

    #[test]
    fn rejects_a_status_the_table_does_not_define() {
        assert!(matches!(
            StatusRequestCfm::read(&[0, 1, 2]),
            Err(MessageError::BadValue {
                field: "Status",
                ..
            })
        ));
    }

    /// The six byte head tables 188 and 189 share.
    fn head(status_type: u8) -> Vec<u8> {
        vec![0x12, 0x34, 0x01, 7, 0, 0x01, status_type]
    }

    #[test]
    fn reads_the_main_info_form() {
        let mut data = head(3);
        data.extend_from_slice(&0xC800u16.to_be_bytes()); // target
        data.extend_from_slice(&0xC000u16.to_be_bytes()); // current
        data.extend_from_slice(&12u16.to_be_bytes()); // remaining
        data.extend_from_slice(&0x0A0B0C0Du32.to_be_bytes());
        data.push(1); // last command originator: user

        let notification = StatusRequestNtf::read(&data).unwrap();

        assert_eq!(notification.session_id, 0x1234);
        assert_eq!(notification.owner, StatusOwner::User);
        assert_eq!(notification.node, 7);
        assert_eq!(notification.run_status, RunStatus::Completed);
        assert_eq!(notification.status_reply, StatusReply::CommandCompletedOk);

        assert_eq!(
            notification.detail,
            StatusDetail::MainInfo {
                target: 0xC800,
                current: 0xC000,
                remaining_seconds: 12,
                last_master_execution_address: 0x0A0B0C0D,
                last_command_originator: CommandOriginator::User,
            }
        );
    }

    #[test]
    fn reads_the_parameter_form_and_keeps_only_the_entries_in_use() {
        let mut data = head(1);
        data.push(2); // status count

        for entry in 0..PARAMETER_ENTRIES {
            data.push(entry);
            data.extend_from_slice(&(entry as u16 * 100).to_be_bytes());
        }

        let notification = StatusRequestNtf::read(&data).unwrap();

        let StatusDetail::Parameters {
            status_type,
            values,
        } = notification.detail
        else {
            panic!("expected the parameter form");
        };

        assert_eq!(status_type, StatusType::CurrentPosition);
        assert_eq!(
            values,
            vec![
                ParameterStatus {
                    parameter: NodeParameter::Main,
                    value: 0
                },
                ParameterStatus {
                    parameter: NodeParameter::Functional1,
                    value: 100
                },
            ]
        );
    }

    #[test]
    fn rejects_a_status_type_the_table_does_not_define() {
        assert!(matches!(
            StatusRequestNtf::read(&head(4)),
            Err(MessageError::BadValue {
                field: "StatusType",
                ..
            })
        ));
    }

    #[test]
    fn rejects_a_notification_of_the_wrong_width() {
        let mut data = head(3);
        data.extend_from_slice(&[0; 10]);

        assert!(matches!(
            StatusRequestNtf::read(&data),
            Err(MessageError::Truncated { .. })
        ));
    }
}
