//! Opening a session, section by section.
//!
//! The panel does not simply answer: after acknowledging what this sends, it
//! sends the same command back the other way and waits to be acknowledged in
//! turn. So the exchange alternates rather than running one way.

use thiserror::Error;

use super::bcd;
use super::code::Code;
use super::messages::{
    EnterAccessLevel, Incoming, OpenSession, Outgoing, RequestAccess, Response, ResponseCode,
    SoftwareVersion,
};
use super::socket::{Socket, SocketError};
use super::transport::AppSequence;

#[derive(Debug, Error)]
pub enum HandshakeError {
    #[error("the panel refused the access code")]
    AccessRefused,

    #[error("the panel answered {command} with {code:?}")]
    Refused { command: Code, code: ResponseCode },

    #[error("the panel wants an encrypted session, which this does not speak")]
    EncryptionWanted,

    #[error("the panel did not send its {0}")]
    Missing(Code),

    #[error("the access code is not made of digits")]
    BadAccessCode,

    #[error(transparent)]
    Socket(#[from] SocketError),
}

/// Opens a session and raises it to the user access level.
pub async fn open_session(
    socket: &mut Socket,
    access_code: &str,
    sequence: &mut AppSequence,
) -> Result<(), HandshakeError> {
    exchange_sessions(socket, sequence).await?;
    exchange_identifiers(socket, sequence).await?;
    exchange_versions(socket).await?;
    enter_user_level(socket, access_code, sequence).await?;

    Ok(())
}

/// Both sides open a session, each acknowledging the other's.
async fn exchange_sessions(
    socket: &mut Socket,
    sequence: &mut AppSequence,
) -> Result<(), HandshakeError> {
    confirm(
        socket,
        Outgoing::OpenSession(OpenSession::ours()),
        Code::OpenSession,
        sequence,
    )
    .await?;

    let (their_sequence, theirs) = expect(socket, Code::OpenSession).await?;

    let Incoming::OpenSession(theirs) = theirs else {
        return Err(HandshakeError::Missing(Code::OpenSession));
    };

    if theirs.encryption != 0 {
        return Err(HandshakeError::EncryptionWanted);
    }

    tracing::debug!(
        vendor = theirs.vendor,
        version = bcd::decode(&theirs.software_version),
        protocol = bcd::decode(&theirs.protocol_version),
        "the panel opened its session"
    );

    acknowledge(socket, their_sequence).await
}

/// Both sides identify themselves.
async fn exchange_identifiers(
    socket: &mut Socket,
    sequence: &mut AppSequence,
) -> Result<(), HandshakeError> {
    confirm(
        socket,
        Outgoing::RequestAccess(RequestAccess::ours()),
        Code::RequestAccess,
        sequence,
    )
    .await?;

    let (their_sequence, theirs) = expect(socket, Code::RequestAccess).await?;

    if let Incoming::RequestAccess(theirs) = theirs {
        tracing::debug!(identifier = theirs.digits(), "the panel identified itself");
    }

    acknowledge(socket, their_sequence).await
}

/// Both sides state a version. Neither acknowledges the other's.
async fn exchange_versions(socket: &mut Socket) -> Result<(), HandshakeError> {
    socket
        .send(&Outgoing::SoftwareVersion(SoftwareVersion::ours()), None)
        .await?;

    let (_, theirs) = expect(socket, Code::SoftwareVersion).await?;

    if let Incoming::SoftwareVersion(theirs) = theirs {
        tracing::debug!(version = theirs.digits(), "the panel stated its version");
    }

    Ok(())
}

/// Raises the session to the user level, which the rest of the commands need.
async fn enter_user_level(
    socket: &mut Socket,
    access_code: &str,
    sequence: &mut AppSequence,
) -> Result<(), HandshakeError> {
    let level = EnterAccessLevel::user(access_code).ok_or(HandshakeError::BadAccessCode)?;

    match confirm(
        socket,
        Outgoing::EnterAccessLevel(level),
        Code::EnterAccessLevel,
        sequence,
    )
    .await
    {
        Err(HandshakeError::Refused {
            code: ResponseCode::InvalidAccessCode,
            ..
        }) => Err(HandshakeError::AccessRefused),
        other => other,
    }
}

/// Sends a command and waits for the panel to accept it.
async fn confirm(
    socket: &mut Socket,
    message: Outgoing,
    command: Code,
    sequence: &mut AppSequence,
) -> Result<(), HandshakeError> {
    let number = sequence.next_number();
    socket.send(&message, Some(number)).await?;

    loop {
        let (_, answer) = socket.receive().await?;

        let Incoming::Response(response) = answer else {
            // The panel talks while a session is opening. Anything that is
            // not the answer belongs to the normal flow and is not ours to
            // act on yet.
            continue;
        };

        if response.sequence != number {
            continue;
        }

        return match response.code {
            ResponseCode::Success => Ok(()),
            code => Err(HandshakeError::Refused { command, code }),
        };
    }
}

/// Waits for one command from the panel, passing over anything else.
async fn expect(
    socket: &mut Socket,
    command: Code,
) -> Result<(Option<u8>, Incoming), HandshakeError> {
    loop {
        let (sequence, message) = socket.receive().await?;

        let matches = matches!(
            (&message, command),
            (Incoming::OpenSession(_), Code::OpenSession)
                | (Incoming::RequestAccess(_), Code::RequestAccess)
                | (Incoming::SoftwareVersion(_), Code::SoftwareVersion)
        );

        if matches {
            return Ok((sequence, message));
        }
    }
}

/// Tells the panel its command was accepted.
async fn acknowledge(socket: &mut Socket, sequence: Option<u8>) -> Result<(), HandshakeError> {
    let response = Response {
        sequence: sequence.unwrap_or_default(),
        code: ResponseCode::Success,
    };

    socket.send(&Outgoing::Response(response), None).await?;

    Ok(())
}
