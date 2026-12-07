//! The connection to a gateway.
//!
//! One task owns the socket, the call in flight and the subscriber list, so
//! none of it is shared and none of it needs locking. Callers hold a handle
//! that talks to the task over channels.

use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use thiserror::Error;
use tokio::sync::{Mutex, broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{self, MissedTickBehavior};

use super::command::Command;
use super::frame::{Frame, FrameError};
use super::handshake::{self, HandshakeError};
use super::messages::{CommandSendReq, MainParameter, ModeStatus};
use super::messages::{
    Confirm, CsGetSystemtableDataReq, ErrorNtf, ErrorNumber, GetAllNodesInformationNtf,
    GetAllNodesInformationReq, GetStateReq, MessageError, ModeSendReq, RebootReq, Request,
    StatusRequestNtf, StatusRequestReq, StatusType, SystemTableObject,
};
use super::notification::Notification;
use super::session::{Session, next_notification};
use super::socket::{Socket, SocketError};

/// The gateway closes a socket after 15 minutes without traffic, section 4.1.
/// Pinging well inside that window costs one frame and keeps the rule simple,
/// with no dependence on what else the connection is doing.
const KEEPALIVE: Duration = Duration::from_secs(10 * 60);

/// How long a call waits for its confirm.
///
/// The gateway is a small box that answers some calls, the system table above
/// all, only after talking to the actuators. Ten seconds is what the
/// reference client allows, and less than that times out a call the gateway
/// would still have answered.
const CONFIRM_TIMEOUT: Duration = Duration::from_secs(10);

/// How long dialling may take, and how long authenticating may take after
/// it.
///
/// The gateway sometimes accepts the socket and then answers nothing at all.
/// Unbounded, that leaves this task waiting for ever: no error, no second
/// attempt, and a box that reports itself offline with nothing in the log to
/// say why.
const OPEN_TIMEOUT: Duration = Duration::from_secs(15);

/// Pause before dialling again.
const RECONNECT_DELAY: Duration = Duration::from_secs(5);

/// Frames a subscriber may fall behind by before it is told it lost some.
const NOTIFICATION_BACKLOG: usize = 256;

/// Where the connection has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Closed,
    Handshaking,
    Open,
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("not connected to the gateway")]
    Disconnected,

    #[error("the gateway did not answer {0} in time")]
    Timeout(Command),

    #[error("the gateway stopped partway through answering")]
    Quiet,

    #[error("fell {0} frames behind the gateway")]
    Lagged(u64),

    #[error("the gateway refused {0}")]
    Refused(Command),

    #[error("the gateway reported {error} instead of {command}")]
    Gateway {
        command: Command,
        error: ErrorNumber,
    },

    #[error(transparent)]
    Message(#[from] MessageError),

    #[error(transparent)]
    Frame(#[from] FrameError),
}

#[derive(Debug, Error)]
enum ConnectionError {
    #[error("the gateway did not finish opening a session in {} seconds", OPEN_TIMEOUT.as_secs())]
    OpenTimeout,

    #[error(transparent)]
    Socket(#[from] SocketError),

    #[error(transparent)]
    Message(#[from] MessageError),

    #[error(transparent)]
    Handshake(#[from] HandshakeError),

    #[error(transparent)]
    Frame(#[from] FrameError),
}

/// A request waiting for its answer.
struct Call {
    frame: Frame,
    confirm: Command,
    reply: oneshot::Sender<Result<Frame, ClientError>>,
}

/// A connection to a gateway, and the task that keeps it up.
///
/// Dropping it leaves no way to reach the task, which ends the next time it
/// looks for work, so the socket outlives the drop by however long that
/// takes. [`Client::shutdown`] waits for the task instead of trusting it to
/// notice, which is worth doing because a gateway allows only two sockets and
/// reclaims one when it is closed, section 4.1.
pub struct Client {
    calls: mpsc::Sender<Call>,
    notifications: broadcast::Sender<Frame>,
    status: watch::Receiver<Status>,
    task: JoinHandle<()>,
    sessions: AtomicU16,
    /// Held across a run of notifications that carries no session id, so two
    /// runs of the same kind cannot read each other's frames.
    collectors: Mutex<()>,
}

impl Client {
    /// Starts the connection. The task behind it dials, authenticates and
    /// redials on its own until the client is shut down or dropped.
    pub fn start(address: String, password: String) -> Self {
        let (calls_sender, calls) = mpsc::channel(16);
        let (notifications, _) = broadcast::channel(NOTIFICATION_BACKLOG);
        let (status_sender, status) = watch::channel(Status::Closed);

        let connection = Connection {
            address,
            password,
            calls,
            notifications: notifications.clone(),
            status: status_sender,
        };

        Self {
            calls: calls_sender,
            notifications,
            status,
            task: tokio::spawn(connection.run()),
            sessions: AtomicU16::new(1),
            collectors: Mutex::new(()),
        }
    }

    /// Sends a request and waits for the confirm that answers it.
    pub async fn execute<RequestType: Request>(
        &self,
        request: RequestType,
    ) -> Result<RequestType::Confirm, ClientError> {
        let frame = Frame::new(RequestType::COMMAND.code(), request.write()?)?;
        let confirm = <RequestType::Confirm as Confirm>::COMMAND;

        let (reply, answer) = oneshot::channel();

        self.calls
            .send(Call {
                frame,
                confirm,
                reply,
            })
            .await
            .map_err(|_| ClientError::Disconnected)?;

        // Dropping the receiver on timeout is what frees the task's slot, so
        // a call that gives up cannot block the next one.
        let answer = time::timeout(CONFIRM_TIMEOUT, answer)
            .await
            .map_err(|_| ClientError::Timeout(RequestType::COMMAND))?
            .map_err(|_| ClientError::Disconnected)??;

        Ok(RequestType::Confirm::read(answer.data())?)
    }

    /// Every frame the gateway sends that no call was waiting for.
    ///
    /// A subscriber that falls more than [`NOTIFICATION_BACKLOG`] frames
    /// behind is told it lost some rather than holding up the connection.
    pub fn notifications(&self) -> broadcast::Receiver<Frame> {
        self.notifications.subscribe()
    }

    /// Follows the connection state, latest value first.
    pub fn status(&self) -> watch::Receiver<Status> {
        self.status.clone()
    }

    /// Restarts the gateway, section 6.5.1. The confirm arrives first, so the
    /// connection drops shortly afterwards and the task redials.
    pub async fn reboot(&self) -> Result<(), ClientError> {
        self.execute(RebootReq).await?;

        Ok(())
    }

    /// Every node the gateway knows, section 8.3.10.
    ///
    /// An empty system table is not a failure: the confirm says so and the
    /// answer is simply empty, table 119.
    pub async fn nodes(&self) -> Result<Vec<GetAllNodesInformationNtf>, ClientError> {
        let _collecting = self.collectors.lock().await;

        // Subscribed before the request, so nothing that answers it is missed.
        let mut notifications = self.notifications();
        let confirm = self.execute(GetAllNodesInformationReq).await?;

        if !confirm.accepted {
            return Ok(Vec::new());
        }

        let mut nodes = Vec::with_capacity(confirm.total_nodes as usize);

        loop {
            match next_notification(&mut notifications).await? {
                Notification::NodeInformation(node) => nodes.push(node),
                Notification::NodeInformationFinished(_) => break,
                _ => continue,
            }
        }

        if nodes.len() != confirm.total_nodes as usize {
            tracing::warn!(
                reported = confirm.total_nodes,
                received = nodes.len(),
                "the gateway sent a different number of nodes than it announced"
            );
        }

        Ok(nodes)
    }

    /// The system table, section 7.2.
    ///
    /// The run ends on a notification that reports none remaining, since no
    /// separate command marks the end of this one.
    pub async fn system_table(&self) -> Result<Vec<SystemTableObject>, ClientError> {
        let _collecting = self.collectors.lock().await;

        let mut notifications = self.notifications();
        self.execute(CsGetSystemtableDataReq).await?;

        let mut objects = Vec::new();

        loop {
            if let Notification::SystemTableData(data) =
                next_notification(&mut notifications).await?
            {
                let remaining = data.remaining;
                objects.extend(data.objects);

                if remaining == 0 {
                    break;
                }
            }
        }

        Ok(objects)
    }

    /// Asks nodes where they are, section 10.3.
    pub async fn node_status(&self, nodes: Vec<u8>) -> Result<Vec<StatusRequestNtf>, ClientError> {
        let session_id = self.next_session_id();
        let mut notifications = self.notifications();

        let confirm = self
            .execute(StatusRequestReq {
                session_id,
                nodes,
                status_type: StatusType::MainInfo,
                functional_parameters: [0, 0],
            })
            .await?;

        if !confirm.accepted {
            return Err(ClientError::Refused(Command::StatusRequestReq));
        }

        let mut statuses = Vec::new();

        loop {
            let notification = next_notification(&mut notifications).await?;

            if notification.session_id() != Some(session_id) {
                continue;
            }

            match notification {
                Notification::StatusRequest(status) => statuses.push(status),
                Notification::SessionFinished(_) => break,
                _ => continue,
            }
        }

        Ok(statuses)
    }

    /// Moves a node's main parameter, section 10.1.1.
    pub async fn set_position(
        &self,
        node: u8,
        position: MainParameter,
    ) -> Result<Session, ClientError> {
        let session_id = self.next_session_id();
        let notifications = self.notifications();

        let confirm = self
            .execute(CommandSendReq::position(session_id, node, position))
            .await?;

        if !confirm.accepted {
            return Err(ClientError::Refused(Command::CommandSendReq));
        }

        Ok(Session::new(session_id, notifications))
    }

    /// Runs the mode every actuator supports, section 10.6.1.
    pub async fn run_default_mode(&self, node: u8) -> Result<Session, ClientError> {
        let session_id = self.next_session_id();
        let notifications = self.notifications();

        let confirm = self
            .execute(ModeSendReq::default_mode(session_id, node))
            .await?;

        if confirm.status != ModeStatus::Accepted {
            return Err(ClientError::Refused(Command::ModeSendReq));
        }

        Ok(Session::new(session_id, notifications))
    }

    /// A session identifier no other session of this client is using.
    ///
    /// Zero is skipped so an identifier is never mistaken for an unset field.
    fn next_session_id(&self) -> u16 {
        loop {
            let id = self.sessions.fetch_add(1, Ordering::Relaxed);

            if id != 0 {
                return id;
            }
        }
    }

    /// Closes the connection and waits for the task to finish.
    ///
    /// Returns once the socket is closed, unlike dropping the client, which
    /// leaves the task to notice in its own time.
    pub async fn shutdown(self) {
        let Self { calls, task, .. } = self;

        // The task stops once it can take no more calls.
        drop(calls);

        if let Err(error) = task.await {
            tracing::warn!(%error, "gateway task did not finish cleanly");
        }
    }
}

/// The task side of the connection: it owns the socket, the call in flight
/// and the ends of the channels the handles talk over.
struct Connection {
    address: String,
    password: String,
    calls: mpsc::Receiver<Call>,
    notifications: broadcast::Sender<Frame>,
    status: watch::Sender<Status>,
}

/// Returned when every handle has been dropped, so there is nothing left to
/// serve and the task stops rather than redialling.
struct Shutdown;

/// What the wait between connection attempts ended with.
enum Pause {
    Retry,
    Shutdown,
}

impl Connection {
    /// Dials, serves and dials again until every handle is gone.
    async fn run(mut self) {
        // Dialling a gateway that nobody is left to talk to would take one of
        // the two sockets it has for no reason.
        while !self.calls.is_closed() {
            match self.serve().await {
                Ok(Shutdown) => break,
                Err(error) => tracing::warn!(%error, "gateway connection ended"),
            }

            self.announce(Status::Closed);

            if let Pause::Shutdown = self.pause().await {
                break;
            }
        }

        self.announce(Status::Closed);
    }

    /// Waits before dialling again.
    ///
    /// Calls that arrive meanwhile are refused rather than left to time out,
    /// and a client that goes away ends the wait at once instead of holding
    /// its shutdown for the rest of the delay.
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

    /// One connection, from dial until it is lost.
    async fn serve(&mut self) -> Result<Shutdown, ConnectionError> {
        let mut socket = time::timeout(OPEN_TIMEOUT, Socket::connect(&self.address))
            .await
            .map_err(|_| ConnectionError::OpenTimeout)??;

        self.announce(Status::Handshaking);

        time::timeout(
            OPEN_TIMEOUT,
            handshake::open_session(&mut socket, &self.password),
        )
        .await
        .map_err(|_| ConnectionError::OpenTimeout)??;

        self.announce(Status::Open);

        let mut pending: Option<Call> = None;

        // An interval is held across iterations, so a tick is never lost to
        // whatever else the loop handled in the meantime.
        let mut keepalive = time::interval(KEEPALIVE);
        keepalive.set_missed_tick_behavior(MissedTickBehavior::Delay);
        keepalive.tick().await;

        loop {
            tokio::select! {
                frame = socket.receive() => {
                    pending = self.dispatch(frame?, pending);
                }

                // A second call waits until the first is answered: the
                // gateway confirms one request at a time.
                call = self.calls.recv(), if pending.is_none() => {
                    let Some(call) = call else {
                        return Ok(Shutdown);
                    };

                    socket.send(&call.frame).await?;
                    pending = Some(call);
                }

                // The caller stopped waiting, so the slot is free again.
                () = abandoned(&mut pending) => {
                    pending = None;
                }

                _ = keepalive.tick() => {
                    // Nothing waits for the confirm, so it reaches the
                    // subscribers like any other unasked-for frame.
                    let request = GetStateReq;
                    let frame = Frame::new(GetStateReq::COMMAND.code(), request.write()?)?;

                    socket.send(&frame).await?;
                }
            }
        }
    }

    /// Hands a frame to the call waiting for it, or to the subscribers.
    fn dispatch(&self, frame: Frame, pending: Option<Call>) -> Option<Call> {
        let Some(call) = pending else {
            // Nothing was waiting, so this is a notification, or the confirm
            // of a keepalive that no caller asked for.
            self.publish(frame);
            return None;
        };

        // An error frame may arrive in place of any expected confirm,
        // section 6.10, so the call ends here rather than waiting out its
        // timeout.
        if frame.command() == ErrorNtf::COMMAND.code() {
            let result = match ErrorNtf::read(frame.data()) {
                Ok(reported) => Err(ClientError::Gateway {
                    command: call.confirm,
                    error: reported.error,
                }),
                Err(error) => Err(ClientError::Message(error)),
            };

            self.publish(frame);
            let _ = call.reply.send(result);

            return None;
        }

        if frame.command() == call.confirm.code() {
            let _ = call.reply.send(Ok(frame));
            return None;
        }

        self.publish(frame);

        Some(call)
    }

    /// Offers a frame to every subscriber. One that has gone away, or has
    /// fallen behind, does not concern the connection.
    fn publish(&self, frame: Frame) {
        let _ = self.notifications.send(frame);
    }

    /// Records where the connection has got to. Nobody listening is fine.
    fn announce(&self, status: Status) {
        let _ = self.status.send(status);
    }
}

/// Resolves when the caller of the pending call has dropped its receiver, and
/// never when there is no pending call.
async fn abandoned(pending: &mut Option<Call>) {
    match pending {
        Some(call) => call.reply.closed().await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::messages::PasswordEnterReq;

    /// A connection with no task behind it, for testing routing alone.
    fn connection() -> (Connection, broadcast::Receiver<Frame>) {
        let (_, calls) = mpsc::channel(1);
        let (notifications, subscriber) = broadcast::channel(8);
        let (status, _) = watch::channel(Status::Closed);

        let connection = Connection {
            address: String::new(),
            password: String::new(),
            calls,
            notifications,
            status,
        };

        (connection, subscriber)
    }

    fn call(confirm: Command) -> (Call, oneshot::Receiver<Result<Frame, ClientError>>) {
        let (reply, answer) = oneshot::channel();

        let call = Call {
            frame: Frame::new(Command::GetStateReq.code(), Vec::new()).unwrap(),
            confirm,
            reply,
        };

        (call, answer)
    }

    fn frame(command: Command, data: Vec<u8>) -> Frame {
        Frame::new(command.code(), data).unwrap()
    }

    /// Refuses every connection, so the task stays in its redial loop.
    const UNREACHABLE: &str = "127.0.0.1:1";

    /// Returns once the task has dropped its end of the status channel.
    async fn drain(status: &mut watch::Receiver<Status>) {
        while status.changed().await.is_ok() {}
    }

    /// Long enough for the task to fail its first dial and start waiting.
    const SETTLE: Duration = Duration::from_millis(100);

    #[tokio::test]
    async fn stops_without_waiting_out_the_redial_delay() {
        let client = Client::start(String::from(UNREACHABLE), String::new());
        time::sleep(SETTLE).await;

        time::timeout(RECONNECT_DELAY / 2, client.shutdown())
            .await
            .expect("shutdown does not wait for the delay to elapse");
    }

    #[tokio::test]
    async fn dropping_the_client_stops_the_task() {
        let client = Client::start(String::from(UNREACHABLE), String::new());

        // The task owns the other end of this, and drops it when it returns.
        let mut status = client.status();

        time::sleep(SETTLE).await;

        // The control: while the client is held, the channel stays open and
        // the wait below has to time out. Without this, the assertion after
        // the drop would also pass if the task had never started.
        let alive = time::timeout(SETTLE, drain(&mut status)).await;
        assert!(alive.is_err(), "the task ended while the client was held");

        drop(client);

        let ended = time::timeout(RECONNECT_DELAY * 2, drain(&mut status)).await;
        assert!(ended.is_ok(), "the task outlived the client");
    }

    #[tokio::test]
    async fn refuses_calls_while_it_has_no_connection() {
        let client = Client::start(String::from(UNREACHABLE), String::new());
        time::sleep(SETTLE).await;

        let error = client
            .execute(PasswordEnterReq {
                password: String::from("whatever"),
            })
            .await
            .expect_err("there is no connection to carry it");

        assert!(matches!(error, ClientError::Disconnected));

        client.shutdown().await;
    }

    #[test]
    fn answers_the_call_waiting_for_the_confirm() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = call(Command::GetStateCfm);

        let pending = connection.dispatch(frame(Command::GetStateCfm, vec![1]), Some(call));

        assert!(pending.is_none());
        assert_eq!(answer.try_recv().unwrap().unwrap().data(), &[1]);
    }

    #[test]
    fn keeps_the_call_waiting_through_an_unrelated_frame() {
        let (connection, mut subscriber) = connection();
        let (call, _answer) = call(Command::GetStateCfm);

        let pending = connection.dispatch(
            frame(Command::NodeStatePositionChangedNtf, vec![9]),
            Some(call),
        );

        assert!(pending.is_some());
        assert_eq!(subscriber.try_recv().unwrap().data(), &[9]);
    }

    #[test]
    fn ends_the_call_on_an_error_frame() {
        let (connection, _subscriber) = connection();
        let (call, mut answer) = call(Command::GetStateCfm);

        let pending = connection.dispatch(frame(Command::ErrorNtf, vec![12]), Some(call));

        assert!(pending.is_none());

        let error = answer.try_recv().unwrap().unwrap_err();

        assert!(matches!(
            error,
            ClientError::Gateway {
                command: Command::GetStateCfm,
                error: ErrorNumber::NotAuthenticated,
            }
        ));
    }

    #[test]
    fn publishes_a_frame_no_call_is_waiting_for() {
        let (connection, mut subscriber) = connection();

        let pending = connection.dispatch(frame(Command::ErrorNtf, vec![7]), None);

        assert!(pending.is_none());
        assert_eq!(subscriber.try_recv().unwrap().data(), &[7]);
    }
}
