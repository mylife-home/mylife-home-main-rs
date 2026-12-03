//! The wire protocol of the io-homecontrol gateway: framing, SLIP packing and
//! the command set. Section numbers in this module refer to the specification
//! under `doc/`.

mod client;
mod command;
mod frame;
mod handshake;
mod messages;
mod notification;
mod session;
mod slip;
mod socket;

pub use client::{Client, Status};
pub use messages::{ActuatorType, MainParameter, StatusDetail};
pub use session::{Session, SessionEvent};
