use super::reader::Reader;
use super::shared::{CommandOriginator, PriorityLevel, PriorityLock};
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// IndexArray is 20 bytes, table 208.
const INDEX_ARRAY: usize = 20;

/// How the command handler answered, table 209.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeStatus {
    Accepted,
    Rejected,
    UnknownClientId,
    SessionIdInUse,
    Busy,
    IllegalParameter,
    Reserved(u8),
}

impl From<u8> for ModeStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Accepted,
            1 => Self::Rejected,
            2 => Self::UnknownClientId,
            3 => Self::SessionIdInUse,
            4 => Self::Busy,
            5 => Self::IllegalParameter,
            value => Self::Reserved(value),
        }
    }
}

/// Runs a mode on one or more actuators, section 10.6.1.
///
/// Every actuator accepts mode number 0 with parameter 0, which is what the
/// driver sends to stop a node where it is.
#[derive(Debug, Clone)]
pub struct ModeSendReq {
    pub session_id: u16,
    pub originator: CommandOriginator,
    pub priority: PriorityLevel,
    pub mode_number: u8,
    pub mode_parameter: u8,
    pub nodes: Vec<u8>,
    pub lock: PriorityLock,
}

impl ModeSendReq {
    /// The mode every actuator supports, addressed to one node.
    pub fn default_mode(session_id: u16, node: u8) -> Self {
        Self {
            session_id,
            originator: CommandOriginator::User,
            priority: PriorityLevel::USER,
            mode_number: 0,
            mode_parameter: 0,
            nodes: vec![node],
            lock: PriorityLock::default(),
        }
    }
}

impl Request for ModeSendReq {
    type Confirm = ModeSendCfm;

    const COMMAND: Command = Command::ModeSendReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        if self.nodes.is_empty() || self.nodes.len() > INDEX_ARRAY {
            return Err(MessageError::FieldTooLong {
                command: Self::COMMAND,
                field: "IndexArray",
                limit: INDEX_ARRAY,
                actual: self.nodes.len(),
            });
        }

        let mut data = Vec::with_capacity(31);

        data.extend_from_slice(&self.session_id.to_be_bytes());
        data.push(self.originator.code());
        data.push(self.priority.code());
        data.push(self.mode_number);
        data.push(self.mode_parameter);

        data.push(self.nodes.len() as u8);
        data.extend_from_slice(&self.nodes);
        data.resize(data.len() + INDEX_ARRAY - self.nodes.len(), 0);

        self.lock.write(&mut data);

        Ok(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeSendCfm {
    pub session_id: u16,
    pub status: ModeStatus,
}

impl Confirm for ModeSendCfm {
    const COMMAND: Command = Command::ModeSendCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let confirm = Self {
            session_id: reader.u16()?,
            status: ModeStatus::from(reader.u8()?),
        };

        reader.finish()?;

        Ok(confirm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_frame_the_table_describes() {
        let data = ModeSendReq::default_mode(0x1234, 9).write().unwrap();

        assert_eq!(data.len(), 31);
        assert_eq!(&data[0..2], &0x1234u16.to_be_bytes());
        assert_eq!(data[2], 1); // originator: user
        assert_eq!(data[3], 3); // priority: user level
        assert_eq!(data[4], 0); // mode number
        assert_eq!(data[5], 0); // mode parameter
        assert_eq!(data[6], 1); // index array count
        assert_eq!(data[7], 9); // the node
        assert!(data[8..27].iter().all(|byte| *byte == 0));
        assert_eq!(&data[27..31], &[0, 0, 0, 255]); // no new lock
    }

    #[test]
    fn reads_each_status_the_table_defines() {
        for (value, expected) in [
            (0, ModeStatus::Accepted),
            (1, ModeStatus::Rejected),
            (2, ModeStatus::UnknownClientId),
            (3, ModeStatus::SessionIdInUse),
            (4, ModeStatus::Busy),
            (5, ModeStatus::IllegalParameter),
            (9, ModeStatus::Reserved(9)),
        ] {
            let confirm = ModeSendCfm::read(&[0, 1, value]).unwrap();
            assert_eq!(confirm.status, expected);
        }
    }
}
