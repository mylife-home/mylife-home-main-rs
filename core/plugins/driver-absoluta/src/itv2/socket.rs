//! The connection to a panel: a TCP stream with the four layers over it.

use std::collections::VecDeque;

use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::codec::CodecError;
use super::data::{self, DataError};
use super::frame::{FrameError, Unframer, frame};
use super::messages::{Incoming, Outgoing};
use super::packets::{self, PacketsError};
use super::transport::{Incoming as Transported, Sequence, TransportError};

/// Large enough for several commands per read.
const READ_BUFFER: usize = 2048;

#[derive(Debug, Error)]
pub enum SocketError {
    #[error("could not reach the panel: {0}")]
    Connect(#[source] std::io::Error),

    #[error("connection lost: {0}")]
    Io(#[source] std::io::Error),

    #[error("the panel closed the connection")]
    Closed,

    #[error(transparent)]
    Frame(#[from] FrameError),

    #[error(transparent)]
    Data(#[from] DataError),

    #[error(transparent)]
    Transport(#[from] TransportError),

    #[error(transparent)]
    Packets(#[from] PacketsError),

    #[error(transparent)]
    Codec(#[from] CodecError),
}

/// One connection, reading and writing whole commands.
pub struct Socket {
    stream: TcpStream,
    unframer: Unframer,
    sequence: Sequence,
    buffer: Box<[u8; READ_BUFFER]>,
    /// Commands taken from a message that carried several.
    queued: VecDeque<Vec<u8>>,
}

impl Socket {
    /// Connects to `address`, given as `host:port`.
    pub async fn connect(address: &str) -> Result<Self, SocketError> {
        let stream = TcpStream::connect(address)
            .await
            .map_err(SocketError::Connect)?;

        // Commands are small and answered one at a time, so waiting to batch
        // them only adds latency.
        let _ = stream.set_nodelay(true);

        Ok(Self {
            stream,
            unframer: Unframer::default(),
            sequence: Sequence::new(),
            buffer: Box::new([0; READ_BUFFER]),
            queued: VecDeque::new(),
        })
    }

    /// Sends a command, with the application sequence number for those that
    /// carry one.
    pub async fn send(
        &mut self,
        message: &Outgoing,
        sequence: Option<u8>,
    ) -> Result<(), SocketError> {
        let command = message.encode(sequence)?;

        self.write(&command).await
    }

    /// Whether the panel is owed an acknowledgement.
    pub fn owes_acknowledgement(&self) -> bool {
        self.sequence.owes_acknowledgement()
    }

    /// Whether the panel has caught up with the last command sent.
    pub fn ready_for_command(&self) -> bool {
        self.sequence.ready_for_command()
    }

    /// Acknowledges without saying anything, for when there is nothing to
    /// send but the panel is still owed one.
    pub async fn acknowledge(&mut self) -> Result<(), SocketError> {
        self.write(&[]).await
    }

    /// Waits for the next command.
    pub async fn receive(&mut self) -> Result<(Option<u8>, Incoming), SocketError> {
        loop {
            if let Some(command) = self.queued.pop_front() {
                return Ok(Incoming::decode(&command)?);
            }

            if let Some(unframed) = self.unframer.next_frame() {
                self.unpack(&unframed)?;

                // The panel repeats a message it has not been told about,
                // about once a second, and gives up on the connection if
                // that goes on. So this cannot wait until there is
                // something to say.
                if self.owes_acknowledgement() {
                    self.acknowledge().await?;
                }

                continue;
            }

            if let Some(preamble) = self.unframer.take_preamble() {
                tracing::debug!(bytes = preamble.len(), "the panel sent an identifier");
            }

            let read = self
                .stream
                .read(self.buffer.as_mut_slice())
                .await
                .map_err(SocketError::Io)?;

            if read == 0 {
                return Err(SocketError::Closed);
            }

            self.unframer.push(&self.buffer[..read])?;
        }
    }

    /// Takes a frame down through the layers and queues what it carried.
    fn unpack(&mut self, unframed: &[u8]) -> Result<(), SocketError> {
        let message = data::decode(unframed)?;

        let body = match self.sequence.decode(message)? {
            Transported::Message(body) => body,

            // An acknowledgement carries nothing, and a repeat was handled
            // when it first arrived.
            Transported::Acknowledgement | Transported::Repeat => return Ok(()),
        };

        for command in packets::split(body)? {
            self.queued.push_back(command.to_vec());
        }

        Ok(())
    }

    async fn write(&mut self, command: &[u8]) -> Result<(), SocketError> {
        let sequenced = self.sequence.encode(command);
        let wrapped = data::encode(&sequenced)?;

        self.stream
            .write_all(&frame(&wrapped))
            .await
            .map_err(SocketError::Io)
    }
}
