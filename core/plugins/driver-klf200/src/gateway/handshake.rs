//! Opening a session, section 5: the gateway accepts nothing else until the
//! password has been confirmed.

use thiserror::Error;

use super::command::Command;
use super::frame::{Frame, FrameError};
use super::messages::{Confirm, MessageError, PasswordEnterReq, Request};
use super::socket::{Socket, SocketError};

#[derive(Debug, Error)]
pub enum HandshakeError {
    #[error("the gateway rejected the password")]
    Rejected,

    #[error("expected {expected}, got command {actual:#06x}")]
    Unexpected { expected: Command, actual: u16 },

    #[error(transparent)]
    Socket(#[from] SocketError),

    #[error(transparent)]
    Message(#[from] MessageError),

    #[error(transparent)]
    Frame(#[from] FrameError),
}

/// Authenticates the connection.
pub async fn authenticate(socket: &mut Socket, password: &str) -> Result<(), HandshakeError> {
    let request = PasswordEnterReq {
        password: String::from(password),
    };

    if execute(socket, &request).await?.success {
        Ok(())
    } else {
        Err(HandshakeError::Rejected)
    }
}

/// Sends a request and reads back its confirm.
///
/// Nothing else is in flight while the session is being opened, so the next
/// frame is the answer and no correlation is needed.
async fn execute<RequestType: Request>(
    socket: &mut Socket,
    request: &RequestType,
) -> Result<RequestType::Confirm, HandshakeError> {
    let frame = Frame::new(RequestType::COMMAND.code(), request.write()?)?;
    socket.send(&frame).await?;

    let answer = socket.receive().await?;
    let expected = <RequestType::Confirm as Confirm>::COMMAND;

    if answer.command() != expected.code() {
        return Err(HandshakeError::Unexpected {
            expected,
            actual: answer.command(),
        });
    }

    Ok(RequestType::Confirm::read(answer.data())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens a real session against a gateway.
    ///
    /// Ignored because it needs the hardware. Run it with the address in
    /// `KLF200_ADDRESS`, as `host:port`:
    ///
    /// ```text
    /// KLF200_ADDRESS=... cargo test -p core-plugins-driver-klf200 -- --ignored --nocapture
    /// ```
    ///
    /// A gateway accepts two connections at once and leaks one that breaks
    /// without a close, section 4.1, so this opens one and drops it.
    #[tokio::test]
    #[ignore = "needs a gateway on the network"]
    async fn talks_to_a_gateway() {
        let address = std::env::var("KLF200_ADDRESS").expect("KLF200_ADDRESS is unset");

        let mut socket = Socket::connect(&address).await.expect("connect");

        // A wrong password exercises the same path as a right one and reaches
        // the same confirm, so the round trip is provable without a secret.
        let error = authenticate(&mut socket, "not-the-password")
            .await
            .expect_err("a wrong password is rejected");

        assert!(matches!(error, HandshakeError::Rejected));
    }
}
