//! The wire protocol of the io-homecontrol gateway: framing, SLIP packing and
//! the command set. Section numbers in this module refer to the specification
//! under `doc/`.

mod client;
mod command;
mod frame;
mod handshake;
mod messages;
mod slip;
mod socket;

pub use client::{Client, ClientError, Status};
pub use command::{Command, UnknownCommand};
pub use frame::{Frame, FrameError};
pub use handshake::{HandshakeError, authenticate};
pub use messages::{
    Confirm, ErrorNtf, ErrorNumber, MessageError, PasswordEnterCfm, PasswordEnterReq, Request,
};
pub use slip::{Decoder, SlipError, encode};
pub use socket::{Socket, SocketError};
