//! The frames exchanged with the gateway. A request names the confirm that
//! acknowledges it, section 4.6, so a caller gets back the matching type
//! without inspecting the command code.

use thiserror::Error;

use super::command::Command;

mod command_send;
mod error;
mod mode;
mod node;
mod parameter;
mod password;
mod reader;
mod reboot;
mod shared;
mod state;
mod status_request;
mod system_table;
mod version;

pub use command_send::{
    CommandRemainingTimeNtf, CommandRunStatusNtf, CommandSendCfm, CommandSendReq, PARAMETER_COUNT,
    SessionFinishedNtf,
};
pub use error::{ErrorNtf, ErrorNumber};
pub use mode::{ModeSendCfm, ModeSendReq, ModeStatus};
pub use node::{
    Alias, GetAllNodesInformationCfm, GetAllNodesInformationFinishedNtf, GetAllNodesInformationNtf,
    GetAllNodesInformationReq,
};
pub use parameter::MainParameter;
pub use password::{PasswordEnterCfm, PasswordEnterReq};
pub use reboot::{RebootCfm, RebootReq};
pub use shared::{
    CommandOriginator, NodeParameter, PriorityLevel, PriorityLock, RunStatus, StatusOwner,
    StatusReply,
};
pub use state::{GatewayState, GetStateCfm, GetStateReq, SubState};
pub use status_request::{
    ParameterStatus, StatusDetail, StatusRequestCfm, StatusRequestNtf, StatusRequestReq, StatusType,
};
pub use system_table::{
    ActuatorType, CsGetSystemtableDataCfm, CsGetSystemtableDataNtf, CsGetSystemtableDataReq,
    IoManufacturer, PowerSaveMode, SystemTableObject,
};
pub use version::{GetProtocolVersionCfm, GetProtocolVersionReq};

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
