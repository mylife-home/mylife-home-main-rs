//! The frames exchanged with the gateway. A request names the confirm that
//! acknowledges it, section 4.6, so a caller gets back the matching type
//! without inspecting the command code.

use thiserror::Error;

use super::command::Command;

mod error;
mod password;

pub use error::{ErrorNtf, ErrorNumber};
pub use password::{PasswordEnterCfm, PasswordEnterReq};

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
