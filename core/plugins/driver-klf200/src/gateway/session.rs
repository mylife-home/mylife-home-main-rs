//! Following an activation from its confirm to its session finished
//! notification, section 10.1.

use std::time::Duration;

use tokio::sync::broadcast;
use tokio::time;

use super::client::ClientError;
use super::command::Command;
use super::frame::Frame;
use super::messages::{CommandRemainingTimeNtf, CommandRunStatusNtf};
use super::notification::Notification;

/// How long a run of notifications may go quiet before it is given up on.
///
/// Measured between frames rather than across the run, so a gateway working
/// through many nodes is not cut off for taking a while over all of them.
const QUIET_TIMEOUT: Duration = Duration::from_secs(30);

/// Something a node reported while working through an activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent {
    /// Sent twice per node, before and after it moves, section 10.1.3.
    RunStatus(CommandRunStatusNtf),
    RemainingTime(CommandRemainingTimeNtf),
}

/// An activation in progress.
///
/// Dropping it stops following the activation. The gateway carries on
/// regardless: a session is a view of what the gateway is doing, not a hold
/// on it.
pub struct Session {
    id: u16,
    notifications: broadcast::Receiver<Frame>,
    finished: bool,
}

impl Session {
    pub fn new(id: u16, notifications: broadcast::Receiver<Frame>) -> Self {
        Self {
            id,
            notifications,
            finished: false,
        }
    }

    pub fn id(&self) -> u16 {
        self.id
    }

    /// The next event, or nothing once the gateway has finished the session.
    pub async fn next(&mut self) -> Option<Result<SessionEvent, ClientError>> {
        if self.finished {
            return None;
        }

        loop {
            let notification = match next_notification(&mut self.notifications).await {
                Ok(notification) => notification,
                Err(error) => {
                    self.finished = true;
                    return Some(Err(error));
                }
            };

            // Other sessions share this stream, so anything belonging to one
            // of them is not ours to report.
            if notification.session_id() != Some(self.id) {
                continue;
            }

            return match notification {
                Notification::CommandRunStatus(status) => Some(Ok(SessionEvent::RunStatus(status))),
                Notification::CommandRemainingTime(time) => {
                    Some(Ok(SessionEvent::RemainingTime(time)))
                }
                Notification::SessionFinished(_) => {
                    self.finished = true;
                    None
                }
                _ => continue,
            };
        }
    }
}

/// The next notification the driver follows.
///
/// Frames it does not follow, and frames it cannot read, are passed over: one
/// unreadable notification is not a reason to abandon a run.
pub async fn next_notification(
    notifications: &mut broadcast::Receiver<Frame>,
) -> Result<Notification, ClientError> {
    loop {
        let received = time::timeout(QUIET_TIMEOUT, notifications.recv())
            .await
            .map_err(|_| ClientError::Quiet)?;

        let frame = match received {
            Ok(frame) => frame,
            Err(broadcast::error::RecvError::Lagged(count)) => {
                return Err(ClientError::Lagged(count));
            }
            Err(broadcast::error::RecvError::Closed) => return Err(ClientError::Disconnected),
        };

        match Notification::read(&frame) {
            Ok(Some(notification)) => return Ok(notification),
            Ok(None) => continue,
            Err(error) => {
                let command = Command::try_from(frame.command());
                tracing::warn!(%error, ?command, "could not read a notification");
                continue;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::messages::SessionFinishedNtf;

    fn frame(command: Command, data: Vec<u8>) -> Frame {
        Frame::new(command.code(), data).unwrap()
    }

    fn run_status(session_id: u16, node: u8) -> Frame {
        let mut data = session_id.to_be_bytes().to_vec();
        data.extend_from_slice(&[1, node, 0, 0xC0, 0x00, 2, 1, 0, 0, 0, 0]);

        frame(Command::CommandRunStatusNtf, data)
    }

    #[tokio::test]
    async fn reports_the_events_of_its_own_session() {
        let (sender, receiver) = broadcast::channel(16);
        let mut session = Session::new(7, receiver);

        sender.send(run_status(9, 1)).unwrap(); // another session
        sender.send(run_status(7, 2)).unwrap();
        sender
            .send(frame(
                Command::SessionFinishedNtf,
                7u16.to_be_bytes().to_vec(),
            ))
            .unwrap();

        let Some(Ok(SessionEvent::RunStatus(status))) = session.next().await else {
            panic!("expected a run status for this session");
        };

        assert_eq!(status.session_id, 7);
        assert_eq!(status.node, 2);

        assert!(session.next().await.is_none());
    }

    #[tokio::test]
    async fn stays_finished_once_the_session_ends() {
        let (sender, receiver) = broadcast::channel(16);
        let mut session = Session::new(7, receiver);

        sender
            .send(frame(
                Command::SessionFinishedNtf,
                7u16.to_be_bytes().to_vec(),
            ))
            .unwrap();

        assert!(session.next().await.is_none());
        assert!(session.next().await.is_none());
    }

    #[tokio::test]
    async fn ignores_a_session_finished_belonging_to_another_session() {
        let (sender, receiver) = broadcast::channel(16);
        let mut session = Session::new(7, receiver);

        sender
            .send(frame(
                Command::SessionFinishedNtf,
                9u16.to_be_bytes().to_vec(),
            ))
            .unwrap();
        sender.send(run_status(7, 3)).unwrap();

        let Some(Ok(SessionEvent::RunStatus(status))) = session.next().await else {
            panic!("the other session's end should not have finished this one");
        };

        assert_eq!(status.node, 3);
    }

    #[tokio::test]
    async fn reports_the_connection_going_away() {
        let (sender, receiver) = broadcast::channel::<Frame>(16);
        let mut session = Session::new(7, receiver);

        drop(sender);

        assert!(matches!(
            session.next().await,
            Some(Err(ClientError::Disconnected))
        ));
    }

    #[test]
    fn session_finished_carries_its_session() {
        let notification = Notification::SessionFinished(SessionFinishedNtf { session_id: 3 });
        assert_eq!(notification.session_id(), Some(3));
    }
}
