use super::parameter::MainParameter;
use super::reader::Reader;
use super::shared::{
    CommandOriginator, NodeParameter, PriorityLevel, PriorityLock, RunStatus, StatusOwner,
    StatusReply,
};
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// IndexArray is 20 bytes, table 163.
const INDEX_ARRAY: usize = 20;

/// The main parameter and FP1 to FP16 share a 34 byte array, table 163.
pub const PARAMETER_COUNT: usize = 17;

/// Sets a new position on one or more actuators, section 10.1.1.
///
/// Each addressed node answers with two run status notifications, one before
/// and one after it moves, and the session ends with a session finished
/// notification.
#[derive(Debug, Clone)]
pub struct CommandSendReq {
    pub session_id: u16,
    pub originator: CommandOriginator,
    pub priority: PriorityLevel,
    /// Which parameter the activation drives.
    pub parameter_active: NodeParameter,
    /// Values for the main parameter then FP1 to FP16, in that order.
    pub parameter_values: [u16; PARAMETER_COUNT],
    /// Which functional parameters the frame carries, figure 16. The driver
    /// drives the main parameter only and leaves these clear.
    pub functional_parameters: [u8; 2],
    pub nodes: Vec<u8>,
    pub lock: PriorityLock,
}

impl CommandSendReq {
    /// An activation that drives one node's main parameter and takes no lock,
    /// which is every move this driver makes.
    pub fn position(session_id: u16, node: u8, position: MainParameter) -> Self {
        let mut parameter_values = [0; PARAMETER_COUNT];
        parameter_values[0] = position.code();

        Self {
            session_id,
            originator: CommandOriginator::User,
            priority: PriorityLevel::USER,
            parameter_active: NodeParameter::Main,
            parameter_values,
            functional_parameters: [0, 0],
            nodes: vec![node],
            lock: PriorityLock::default(),
        }
    }
}

impl Request for CommandSendReq {
    type Confirm = CommandSendCfm;

    const COMMAND: Command = Command::CommandSendReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        if self.nodes.is_empty() || self.nodes.len() > INDEX_ARRAY {
            return Err(MessageError::FieldTooLong {
                command: Self::COMMAND,
                field: "IndexArray",
                limit: INDEX_ARRAY,
                actual: self.nodes.len(),
            });
        }

        let mut data = Vec::with_capacity(66);

        data.extend_from_slice(&self.session_id.to_be_bytes());
        data.push(self.originator.code());
        data.push(self.priority.code());
        data.push(self.parameter_active.code());
        data.extend_from_slice(&self.functional_parameters);

        for value in self.parameter_values {
            data.extend_from_slice(&value.to_be_bytes());
        }

        data.push(self.nodes.len() as u8);
        data.extend_from_slice(&self.nodes);
        data.resize(data.len() + INDEX_ARRAY - self.nodes.len(), 0);

        self.lock.write(&mut data);

        Ok(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSendCfm {
    pub session_id: u16,
    /// Whether the command handler took it, table 172.
    pub accepted: bool,
}

impl Confirm for CommandSendCfm {
    const COMMAND: Command = Command::CommandSendCfm;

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

/// How a node is getting on, table 173. Two arrive per node, one before the
/// movement and one after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRunStatusNtf {
    pub session_id: u16,
    pub owner: StatusOwner,
    pub node: u8,
    pub parameter: NodeParameter,
    pub value: u16,
    pub run_status: RunStatus,
    pub status_reply: StatusReply,
    /// Set when the status reply is
    /// [`StatusReply::InformationCode`], table 173.
    pub information_code: u32,
}

impl CommandRunStatusNtf {
    pub const COMMAND: Command = Command::CommandRunStatusNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let notification = Self {
            session_id: reader.u16()?,
            owner: StatusOwner::from(reader.u8()?),
            node: reader.u8()?,
            parameter: NodeParameter::from(reader.u8()?),
            value: reader.u16()?,
            run_status: RunStatus::from(reader.u8()?),
            status_reply: StatusReply::from(reader.u8()?),
            information_code: reader.u32()?,
        };

        reader.finish()?;

        Ok(notification)
    }
}

/// How long until a node is where it was told to go, table 178.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRemainingTimeNtf {
    pub session_id: u16,
    pub node: u8,
    pub parameter: NodeParameter,
    pub seconds: u16,
}

impl CommandRemainingTimeNtf {
    pub const COMMAND: Command = Command::CommandRemainingTimeNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let notification = Self {
            session_id: reader.u16()?,
            node: reader.u8()?,
            parameter: NodeParameter::from(reader.u8()?),
            seconds: reader.u16()?,
        };

        reader.finish()?;

        Ok(notification)
    }
}

/// The session is over, table 179. Nothing further arrives for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionFinishedNtf {
    pub session_id: u16,
}

impl SessionFinishedNtf {
    pub const COMMAND: Command = Command::SessionFinishedNtf;

    pub fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let notification = Self {
            session_id: reader.u16()?,
        };

        reader.finish()?;

        Ok(notification)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_frame_the_table_describes() {
        let data = CommandSendReq::position(0x1234, 5, MainParameter::Percent(100))
            .write()
            .unwrap();

        assert_eq!(data.len(), 66);
        assert_eq!(&data[0..2], &0x1234u16.to_be_bytes());
        assert_eq!(data[2], 1); // originator: user
        assert_eq!(data[3], 3); // priority: user level
        assert_eq!(data[4], 0); // parameter active: main
        assert_eq!(&data[5..7], &[0, 0]); // no functional parameters
        assert_eq!(&data[7..9], &0xC800u16.to_be_bytes()); // main parameter
        assert!(data[9..41].iter().all(|byte| *byte == 0)); // FP1 to FP16
        assert_eq!(data[41], 1); // index array count
        assert_eq!(data[42], 5); // the node
        assert!(data[43..62].iter().all(|byte| *byte == 0));
        assert_eq!(&data[62..66], &[0, 0, 0, 255]); // no new lock
    }

    #[test]
    fn refuses_an_activation_addressing_no_node() {
        let mut request = CommandSendReq::position(1, 1, MainParameter::Percent(0));
        request.nodes.clear();

        assert!(matches!(
            request.write(),
            Err(MessageError::FieldTooLong { .. })
        ));
    }

    #[test]
    fn reads_the_confirm() {
        let confirm = CommandSendCfm::read(&[0x12, 0x34, 1]).unwrap();

        assert_eq!(confirm.session_id, 0x1234);
        assert!(confirm.accepted);

        assert!(!CommandSendCfm::read(&[0, 0, 0]).unwrap().accepted);
    }

    #[test]
    fn reads_a_run_status() {
        let data = [
            0x12, 0x34, // session
            0x01, // owner: user
            7,    // node
            0x00, // parameter: main
            0xC0, 0x00, // value
            2,    // run status: active
            0x01, // status reply: completed ok
            0x00, 0x00, 0x00, 0x2A, // information code
        ];

        let notification = CommandRunStatusNtf::read(&data).unwrap();

        assert_eq!(notification.session_id, 0x1234);
        assert_eq!(notification.owner, StatusOwner::User);
        assert_eq!(notification.node, 7);
        assert_eq!(notification.parameter, NodeParameter::Main);
        assert_eq!(notification.value, 0xC000);
        assert_eq!(notification.run_status, RunStatus::Active);
        assert_eq!(notification.status_reply, StatusReply::CommandCompletedOk);
        assert_eq!(notification.information_code, 42);
    }

    #[test]
    fn rejects_a_run_status_of_the_wrong_width() {
        assert!(matches!(
            CommandRunStatusNtf::read(&[0; 12]),
            Err(MessageError::Truncated { .. })
        ));
        assert!(matches!(
            CommandRunStatusNtf::read(&[0; 14]),
            Err(MessageError::Trailing { .. })
        ));
    }

    #[test]
    fn reads_a_remaining_time() {
        let notification = CommandRemainingTimeNtf::read(&[0x12, 0x34, 7, 0x00, 0, 30]).unwrap();

        assert_eq!(notification.session_id, 0x1234);
        assert_eq!(notification.node, 7);
        assert_eq!(notification.parameter, NodeParameter::Main);
        assert_eq!(notification.seconds, 30);
    }

    #[test]
    fn reads_a_session_finished() {
        assert_eq!(
            SessionFinishedNtf::read(&[0x12, 0x34]).unwrap().session_id,
            0x1234
        );
        assert!(SessionFinishedNtf::read(&[0x12]).is_err());
    }
}
