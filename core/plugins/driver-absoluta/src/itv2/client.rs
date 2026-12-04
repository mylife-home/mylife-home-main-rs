//! The connection to a panel.
//!
//! One task owns the socket, the command in flight and the subscriber list,
//! so none of it is shared and none of it needs locking. Callers hold a
//! handle that talks to the task over channels.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use thiserror::Error;
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{self, Instant};

use super::code::Code;
use super::codec::CodecError;
use super::handshake::{self, HandshakeError};
use super::messages::{
    Configuration, ErrorCode, Incoming, Outgoing, PartitionStatus, ResponseCode, UserActivity,
    ZoneStatus,
};
use super::socket::{Socket, SocketError};
use super::transport::AppSequence;

/// The panel expects to hear something every few seconds, so a connection
/// with nothing to say says it is still there instead.
const KEEP_ALIVE_IDLE: Duration = Duration::from_secs(5);

/// How long the panel is left alone once the session is open.
///
/// It pushes its capabilities, its assignments and a first status of its own
/// accord, and a command sent before it has finished is dropped without a
/// word: no acknowledgement, no answer, and the session ends a few seconds
/// later. Measured at about 1.7 seconds here; the reference client waits
/// three.
const SETTLE: Duration = Duration::from_secs(3);

/// A panel that says nothing at all for this long is taken to be gone.
const SILENCE: Duration = Duration::from_secs(45);

/// How long a command waits for its answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);

/// Pause before dialling again.
const RECONNECT_DELAY: Duration = Duration::from_secs(5);

/// Commands a subscriber may fall behind by before it is told it lost some.
const NOTIFICATION_BACKLOG: usize = 256;

/// Asked before each connection attempt, with false skipping it.
///
/// A panel takes one client at a time, so there is sometimes a reason not to
/// dial at all. What that reason is belongs to whoever starts the client,
/// not here.
pub type Gate = Arc<dyn Fn() -> Pin<Box<dyn Future<Output = bool> + Send>> + Send + Sync>;

/// Where the connection has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Closed,
    Opening,
    Open,
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("not connected to the panel")]
    Disconnected,

    #[error("the panel did not answer {0} in time")]
    Timeout(Code),

    #[error("the panel answered {command} with {code:?}")]
    Refused { command: Code, code: ResponseCode },

    #[error("the panel rejected {command} with {code:?}")]
    Rejected { command: Code, code: ErrorCode },

    #[error("the panel answered {command} with nothing")]
    NoAnswer { command: Code },

    #[error(transparent)]
    Codec(#[from] CodecError),
}

#[derive(Debug, Error)]
enum ConnectionError {
    #[error(transparent)]
    Socket(#[from] SocketError),

    #[error(transparent)]
    Handshake(#[from] HandshakeError),

    #[error("the panel said nothing for {} seconds", SILENCE.as_secs())]
    Silent,
}

/// A command the task has sent and is waiting on.
struct Pending {
    call: Call,
    /// The number the task gave it, which the answer echoes.
    sequence: Option<u8>,
}

/// A command waiting to be sent.
struct Call {
    message: Outgoing,
    /// The command this was, for reporting what went wrong.
    command: Code,
    /// The command the answer arrives as, when the panel answers with data.
    expect: Option<Code>,
    reply: oneshot::Sender<Result<Option<Incoming>, ClientError>>,
}

/// A connection to a panel, and the task that keeps it up.
///
/// Dropping it leaves no way to reach the task, which ends the next time it
/// looks for work. [`Client::shutdown`] waits for it instead.
pub struct Client {
    calls: mpsc::Sender<Call>,
    notifications: broadcast::Sender<Incoming>,
    status: watch::Receiver<Status>,
    task: JoinHandle<()>,
}

impl Client {
    /// Starts the connection. The task behind it dials, opens a session and
    /// redials on its own.
    pub fn start(address: String, access_code: String, gate: Option<Gate>) -> Self {
        let (calls_sender, calls) = mpsc::channel(16);
        let (notifications, _) = broadcast::channel(NOTIFICATION_BACKLOG);
        let (status_sender, status) = watch::channel(Status::Closed);

        let connection = Connection {
            address,
            access_code,
            gate,
            calls,
            notifications: notifications.clone(),
            status: status_sender,
        };

        Self {
            calls: calls_sender,
            notifications,
            status,
            task: tokio::spawn(connection.run()),
        }
    }

    /// Everything the panel said that no command was waiting for.
    pub fn notifications(&self) -> broadcast::Receiver<Incoming> {
        self.notifications.subscribe()
    }

    /// Follows the connection state, latest value first.
    pub fn status(&self) -> watch::Receiver<Status> {
        self.status.clone()
    }

    /// The state of some partitions.
    pub async fn partition_status(
        &self,
        partitions: &[usize],
    ) -> Result<PartitionStatus, ClientError> {
        match self
            .request(PartitionStatus::request(partitions)?, Code::PartitionStatus)
            .await?
        {
            Incoming::PartitionStatus(status) => Ok(status),
            _ => Err(ClientError::NoAnswer {
                command: Code::PartitionStatus,
            }),
        }
    }

    /// The state of a run of zones.
    pub async fn zone_status(&self, first: usize, count: usize) -> Result<ZoneStatus, ClientError> {
        match self
            .request(ZoneStatus::request(first, count)?, Code::ZoneStatus)
            .await?
        {
            Incoming::ZoneStatus(status) => Ok(status),
            _ => Err(ClientError::NoAnswer {
                command: Code::ZoneStatus,
            }),
        }
    }

    /// What a partition is called.
    pub async fn partition_label(&self, partition: u32) -> Result<String, ClientError> {
        self.label(Configuration::partition_label(partition)?).await
    }

    /// What a zone is called.
    pub async fn zone_label(&self, zone: u32) -> Result<String, ClientError> {
        self.label(Configuration::zone_label(zone)?).await
    }

    async fn label(&self, body: Vec<u8>) -> Result<String, ClientError> {
        let answer = self.request(body, Code::Configuration).await?;

        let Incoming::Configuration(configuration) = answer else {
            return Err(ClientError::NoAnswer {
                command: Code::Configuration,
            });
        };

        configuration.label().ok_or(ClientError::NoAnswer {
            command: Code::Configuration,
        })
    }

    /// Asks the panel for something and waits for the answer.
    async fn request(&self, body: Vec<u8>, expect: Code) -> Result<Incoming, ClientError> {
        self.call(Outgoing::Request(body), Code::Request, Some(expect))
            .await?
            .ok_or(ClientError::NoAnswer { command: expect })
    }

    async fn call(
        &self,
        message: Outgoing,
        command: Code,
        expect: Option<Code>,
    ) -> Result<Option<Incoming>, ClientError> {
        let (reply, answer) = oneshot::channel();

        self.calls
            .send(Call {
                message,
                command,
                expect,
                reply,
            })
            .await
            .map_err(|_| ClientError::Disconnected)?;

        // Dropping the receiver on timeout is what frees the task's slot.
        time::timeout(ANSWER_TIMEOUT, answer)
            .await
            .map_err(|_| ClientError::Timeout(command))?
            .map_err(|_| ClientError::Disconnected)?
    }

    /// Closes the connection and waits for the task to finish.
    pub async fn shutdown(self) {
        let Self { calls, task, .. } = self;

        drop(calls);

        if let Err(error) = task.await {
            tracing::warn!(%error, "the panel task did not finish cleanly");
        }
    }
}

/// The task side of the connection.
struct Connection {
    address: String,
    access_code: String,
    gate: Option<Gate>,
    calls: mpsc::Receiver<Call>,
    notifications: broadcast::Sender<Incoming>,
    status: watch::Sender<Status>,
}

/// Returned when every handle has been dropped.
struct Shutdown;

/// What the wait between connection attempts ended with.
enum Pause {
    Retry,
    Shutdown,
}

impl Connection {
    async fn run(mut self) {
        // Dialling a panel nobody is left to talk to serves no one.
        while !self.calls.is_closed() {
            if !self.may_dial().await {
                if let Pause::Shutdown = self.pause().await {
                    break;
                }

                continue;
            }

            match self.serve().await {
                Ok(Shutdown) => break,
                Err(error) => tracing::warn!(%error, "panel connection ended"),
            }

            self.announce(Status::Closed);

            if let Pause::Shutdown = self.pause().await {
                break;
            }
        }

        self.announce(Status::Closed);
    }

    /// One connection, from dial until it is lost.
    async fn serve(&mut self) -> Result<Shutdown, ConnectionError> {
        let mut socket = Socket::connect(&self.address).await?;
        self.announce(Status::Opening);

        let mut sequence = AppSequence::default();
        handshake::open_session(&mut socket, &self.access_code, &mut sequence).await?;

        self.announce(Status::Open);

        let mut pending: Option<Pending> = None;
        let mut last_write = Instant::now();

        let mut settled = false;
        let settle = time::sleep(SETTLE);
        tokio::pin!(settle);

        let silence = time::sleep(SILENCE);
        tokio::pin!(silence);

        let mut idle = time::interval(KEEP_ALIVE_IDLE);
        idle.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
        idle.tick().await;

        loop {
            // Whether the panel is in a state to be given a command: done
            // settling, nothing already in flight, and caught up with the
            // last one. It carries one at a time, and numbering a second
            // before the first comes back makes it restart the session.
            let ready = settled && pending.is_none() && socket.ready_for_command();

            tokio::select! {
                received = socket.receive() => {
                    let (_, message) = received?;
                    silence.as_mut().reset(Instant::now() + SILENCE);

                    pending = self.dispatch(message, pending);
                }

                call = self.calls.recv(), if ready => {
                    let Some(call) = call else {
                        // Telling the panel frees its one client slot now
                        // rather than when it notices the socket went.
                        let _ = socket.send(&Outgoing::EndSession, None).await;

                        return Ok(Shutdown);
                    };

                    let number = call.command.is_sequenced().then(|| sequence.next_number());

                    socket.send(&call.message, number).await?;
                    last_write = Instant::now();

                    pending = Some(Pending {
                        call,
                        sequence: number,
                    });
                }

                // The caller stopped waiting, so the slot is free again.
                () = abandoned(&mut pending) => {
                    pending = None;
                }

                () = &mut settle, if !settled => settled = true,

                _ = idle.tick() => {
                    if last_write.elapsed() < KEEP_ALIVE_IDLE {
                        continue;
                    }

                    // An acknowledgement the panel is owed says the same
                    // thing and is owed anyway.
                    if socket.owes_acknowledgement() {
                        socket.acknowledge().await?;
                        last_write = Instant::now();
                        continue;
                    }

                    // There is no room for this one: either the panel is
                    // still settling, or it has yet to come back on the
                    // command it already has, which is sign of life enough.
                    if !ready {
                        continue;
                    }

                    // Nothing waits on the answer: it arrives as an ordinary
                    // response and goes to the subscribers, who have no use
                    // for it.
                    let number = sequence.next_number();
                    let keep_alive = Outgoing::UserActivity(UserActivity::keep_alive());

                    socket.send(&keep_alive, Some(number)).await?;

                    last_write = Instant::now();
                }

                () = &mut silence => return Err(ConnectionError::Silent),
            }
        }
    }

    /// Whether anything is holding this attempt back.
    async fn may_dial(&self) -> bool {
        match &self.gate {
            Some(gate) => gate().await,
            None => true,
        }
    }

    /// Waits before dialling again, refusing calls meanwhile.
    async fn pause(&mut self) -> Pause {
        let delay = time::sleep(RECONNECT_DELAY);
        tokio::pin!(delay);

        loop {
            tokio::select! {
                () = &mut delay => return Pause::Retry,

                call = self.calls.recv() => match call {
                    Some(call) => {
                        let _ = call.reply.send(Err(ClientError::Disconnected));
                    }
                    None => return Pause::Shutdown,
                },
            }
        }
    }

    /// Hands a command to whatever was waiting for it, or to the subscribers.
    fn dispatch(&self, message: Incoming, pending: Option<Pending>) -> Option<Pending> {
        let Some(Pending { call, sequence }) = pending else {
            self.publish(message);
            return None;
        };

        // The panel refuses a command outright by naming it back.
        if let Incoming::Refusal(refusal) = &message
            && refusal.command == call.command.number()
        {
            let _ = call.reply.send(Err(ClientError::Rejected {
                command: call.command,
                code: refusal.code,
            }));

            return None;
        }

        // Or it accepts, which for a command carrying no answer is the whole
        // reply and for one carrying an answer means the answer failed. The
        // sequence says which command is being answered.
        if let Incoming::Response(response) = &message
            && Some(response.sequence) == sequence
        {
            let answered = match response.code {
                ResponseCode::Success if call.expect.is_none() => Ok(None),
                ResponseCode::Success => Err(ClientError::NoAnswer {
                    command: call.command,
                }),
                code => Err(ClientError::Refused {
                    command: call.command,
                    code,
                }),
            };

            let _ = call.reply.send(answered);

            return None;
        }

        // Or the answer arrives as the command that was asked for.
        if message.code().is_some() && message.code() == call.expect {
            let _ = call.reply.send(Ok(Some(message)));

            return None;
        }

        self.publish(message);

        Some(Pending { call, sequence })
    }

    /// Offers a command to every subscriber. Nobody listening is fine.
    fn publish(&self, message: Incoming) {
        let _ = self.notifications.send(message);
    }

    /// Records where the connection has got to.
    fn announce(&self, status: Status) {
        let _ = self.status.send(status);
    }
}

/// Resolves when the caller of the pending call has given up, and never when
/// there is no pending call.
async fn abandoned(pending: &mut Option<Pending>) {
    match pending {
        Some(pending) => pending.call.reply.closed().await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::itv2::messages::Response;

    fn connection() -> (Connection, broadcast::Receiver<Incoming>) {
        let (_, calls) = mpsc::channel(1);
        let (notifications, subscriber) = broadcast::channel(8);
        let (status, _) = watch::channel(Status::Closed);

        let connection = Connection {
            address: String::new(),
            access_code: String::new(),
            gate: None,
            calls,
            notifications,
            status,
        };

        (connection, subscriber)
    }

    fn pending(
        command: Code,
        expect: Option<Code>,
    ) -> (
        Pending,
        oneshot::Receiver<Result<Option<Incoming>, ClientError>>,
    ) {
        let (reply, answer) = oneshot::channel();

        let pending = Pending {
            call: Call {
                message: Outgoing::EndSession,
                command,
                expect,
                reply,
            },
            sequence: Some(1),
        };

        (pending, answer)
    }

    #[test]
    fn answers_a_command_that_carries_no_data() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = pending(Code::EnterAccessLevel, None);

        let message = Incoming::Response(Response {
            sequence: 1,
            code: ResponseCode::Success,
        });

        assert!(connection.dispatch(message, Some(call)).is_none());
        assert!(answer.try_recv().unwrap().unwrap().is_none());
    }

    #[test]
    fn answers_a_request_with_the_command_it_asked_for() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = pending(Code::Request, Some(Code::PartitionStatus));

        let status = PartitionStatus {
            partitions: vec![1],
            statuses: Vec::new(),
        };

        let pending = connection.dispatch(Incoming::PartitionStatus(status), Some(call));

        assert!(pending.is_none());
        assert!(matches!(
            answer.try_recv().unwrap().unwrap(),
            Some(Incoming::PartitionStatus(_))
        ));
    }

    #[test]
    fn reports_a_command_the_panel_refused() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = pending(Code::EnterAccessLevel, None);

        let message = Incoming::Response(Response {
            sequence: 1,
            code: ResponseCode::InvalidAccessCode,
        });

        connection.dispatch(message, Some(call));

        assert!(matches!(
            answer.try_recv().unwrap().unwrap_err(),
            ClientError::Refused {
                code: ResponseCode::InvalidAccessCode,
                ..
            }
        ));
    }

    #[test]
    fn reports_a_command_the_panel_rejected_outright() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = pending(Code::Request, Some(Code::PartitionStatus));

        // Built the way the panel sends it: the command it refused, then
        // why.
        let mut data = Code::Error.number().to_be_bytes().to_vec();
        data.extend_from_slice(&Code::Request.number().to_be_bytes());
        data.push(2);

        let (_, message) = Incoming::decode(&data).unwrap();

        connection.dispatch(message, Some(call));

        assert!(matches!(
            answer.try_recv().unwrap().unwrap_err(),
            ClientError::Rejected {
                code: ErrorCode::UnknownCommand,
                ..
            }
        ));
    }

    #[test]
    fn keeps_a_command_waiting_through_an_answer_to_another() {
        let (connection, _subscriber) = connection();
        let (call, _answer) = pending(Code::EnterAccessLevel, None);

        // A response numbered for some other command is not this one's.
        let message = Incoming::Response(Response {
            sequence: 9,
            code: ResponseCode::Success,
        });

        assert!(connection.dispatch(message, Some(call)).is_some());
    }

    #[test]
    fn keeps_a_command_waiting_through_a_notification() {
        let (connection, mut subscriber) = connection();
        let (call, _answer) = pending(Code::Request, Some(Code::PartitionStatus));

        let pending = connection.dispatch(Incoming::Poll, Some(call));

        assert!(pending.is_some());
        assert_eq!(subscriber.try_recv().unwrap(), Incoming::Poll);
    }

    #[test]
    fn publishes_what_no_command_is_waiting_for() {
        let (connection, mut subscriber) = connection();

        assert!(connection.dispatch(Incoming::Poll, None).is_none());
        assert_eq!(subscriber.try_recv().unwrap(), Incoming::Poll);
    }
}
