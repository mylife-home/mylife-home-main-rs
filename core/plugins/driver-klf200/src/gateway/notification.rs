//! Reading the frames the gateway sends without being asked.

use super::command::Command;
use super::frame::Frame;
use super::messages::{
    CommandRemainingTimeNtf, CommandRunStatusNtf, CsGetSystemtableDataNtf, ErrorNtf,
    GetAllNodesInformationFinishedNtf, GetAllNodesInformationNtf, MessageError, SessionFinishedNtf,
    StatusRequestNtf,
};

/// A frame the gateway sent on its own.
///
/// The gateway sends more kinds than the driver reads. One it does not read
/// is not an error, so [`Notification::read`] reports it as nothing rather
/// than as a failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notification {
    Error(ErrorNtf),
    NodeInformation(GetAllNodesInformationNtf),
    NodeInformationFinished(GetAllNodesInformationFinishedNtf),
    SystemTableData(CsGetSystemtableDataNtf),
    StatusRequest(StatusRequestNtf),
    CommandRunStatus(CommandRunStatusNtf),
    CommandRemainingTime(CommandRemainingTimeNtf),
    SessionFinished(SessionFinishedNtf),
}

impl Notification {
    /// Reads a frame, or returns nothing for a command the driver does not
    /// follow.
    pub fn read(frame: &Frame) -> Result<Option<Self>, MessageError> {
        let Ok(command) = Command::try_from(frame.command()) else {
            return Ok(None);
        };

        let data = frame.data();

        let notification = match command {
            Command::ErrorNtf => Self::Error(ErrorNtf::read(data)?),

            Command::GetAllNodesInformationNtf => {
                Self::NodeInformation(GetAllNodesInformationNtf::read(data)?)
            }

            Command::GetAllNodesInformationFinishedNtf => {
                Self::NodeInformationFinished(GetAllNodesInformationFinishedNtf::read(data)?)
            }

            Command::CsGetSystemtableDataNtf => {
                Self::SystemTableData(CsGetSystemtableDataNtf::read(data)?)
            }

            Command::StatusRequestNtf => Self::StatusRequest(StatusRequestNtf::read(data)?),

            Command::CommandRunStatusNtf => {
                Self::CommandRunStatus(CommandRunStatusNtf::read(data)?)
            }

            Command::CommandRemainingTimeNtf => {
                Self::CommandRemainingTime(CommandRemainingTimeNtf::read(data)?)
            }

            Command::SessionFinishedNtf => Self::SessionFinished(SessionFinishedNtf::read(data)?),

            _ => return Ok(None),
        };

        Ok(Some(notification))
    }

    /// The session this belongs to, for the notifications that name one.
    pub fn session_id(&self) -> Option<u16> {
        match self {
            Self::StatusRequest(notification) => Some(notification.session_id),
            Self::CommandRunStatus(notification) => Some(notification.session_id),
            Self::CommandRemainingTime(notification) => Some(notification.session_id),
            Self::SessionFinished(notification) => Some(notification.session_id),
            Self::Error(_)
            | Self::NodeInformation(_)
            | Self::NodeInformationFinished(_)
            | Self::SystemTableData(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(command: Command, data: Vec<u8>) -> Frame {
        Frame::new(command.code(), data).unwrap()
    }

    #[test]
    fn reads_a_notification_the_driver_follows() {
        let frame = frame(Command::SessionFinishedNtf, vec![0x12, 0x34]);

        assert_eq!(
            Notification::read(&frame).unwrap(),
            Some(Notification::SessionFinished(SessionFinishedNtf {
                session_id: 0x1234
            }))
        );
    }

    #[test]
    fn passes_over_a_command_the_driver_does_not_follow() {
        let frame = frame(Command::GetStateCfm, vec![0; 6]);

        assert_eq!(Notification::read(&frame).unwrap(), None);
    }

    #[test]
    fn passes_over_a_command_the_specification_does_not_define() {
        let frame = Frame::new(0xFFFF, Vec::new()).unwrap();

        assert_eq!(Notification::read(&frame).unwrap(), None);
    }

    #[test]
    fn reports_a_notification_it_cannot_read() {
        let frame = frame(Command::SessionFinishedNtf, vec![0x12]);

        assert!(Notification::read(&frame).is_err());
    }

    #[test]
    fn names_the_session_of_the_notifications_that_carry_one() {
        let finished = Notification::SessionFinished(SessionFinishedNtf { session_id: 9 });
        assert_eq!(finished.session_id(), Some(9));

        let finished = Notification::NodeInformationFinished(GetAllNodesInformationFinishedNtf);
        assert_eq!(finished.session_id(), None);
    }
}
