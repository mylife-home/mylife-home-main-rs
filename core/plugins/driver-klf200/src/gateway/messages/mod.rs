//! The frames exchanged with the gateway. A request names the confirm that
//! acknowledges it, section 4.6, so a caller gets back the matching type
//! without inspecting the command code.

use thiserror::Error;

use super::command::Command;

mod error;
mod node;
mod password;
mod reader;
mod state;

pub use error::{ErrorNtf, ErrorNumber};
pub use node::{
    Alias, GetAllNodesInformationCfm, GetAllNodesInformationFinishedNtf, GetAllNodesInformationNtf,
    GetAllNodesInformationReq,
};
pub use password::{PasswordEnterCfm, PasswordEnterReq};
pub use state::{GatewayState, GetStateCfm, GetStateReq, SubState};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MessageError {
    #[error("{command} carries {actual} bytes of data, expected {expected}")]
    BadLength {
        command: Command,
        expected: usize,
        actual: usize,
    },

    #[error("{command} carries {value:#04x} in {field}, which is not a defined value")]
    BadValue {
        command: Command,
        field: &'static str,
        value: u8,
    },

    #[error("{field} of {command} is {actual} bytes, the field holds {limit}")]
    FieldTooLong {
        command: Command,
        field: &'static str,
        limit: usize,
        actual: usize,
    },

    #[error("{command} ends {position} bytes in, with {needed} wanted and {available} left")]
    Truncated {
        command: Command,
        position: usize,
        needed: usize,
        available: usize,
    },

    #[error("{command} carries {remaining} bytes past its {layout} byte layout")]
    Trailing {
        command: Command,
        layout: usize,
        remaining: usize,
    },
}

/// A frame sent to the gateway.
pub trait Request {
    /// The frame that acknowledges this one.
    type Confirm: Confirm;

    const COMMAND: Command;

    /// Builds the data field.
    fn write(&self) -> Result<Vec<u8>, MessageError>;
}

/// A frame the gateway sends to acknowledge a request.
pub trait Confirm: Sized {
    const COMMAND: Command;

    /// Parses the data field.
    fn read(data: &[u8]) -> Result<Self, MessageError>;
}
