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

pub use client::{Client, ClientError, Status};
pub use command::{Command, UnknownCommand};
pub use frame::{Frame, FrameError};
pub use handshake::{HandshakeError, open_session};
pub use messages::{
    ActuatorType, Alias, CommandOriginator, CommandRemainingTimeNtf, CommandRunStatusNtf,
    CommandSendCfm, CommandSendReq, Confirm, CsGetSystemtableDataCfm, CsGetSystemtableDataNtf,
    CsGetSystemtableDataReq, ErrorNtf, ErrorNumber, GatewayState, GetAllNodesInformationCfm,
    GetAllNodesInformationFinishedNtf, GetAllNodesInformationNtf, GetAllNodesInformationReq,
    GetProtocolVersionCfm, GetProtocolVersionReq, GetStateCfm, GetStateReq, IoManufacturer,
    MainParameter, MessageError, ModeSendCfm, ModeSendReq, ModeStatus, NodeParameter,
    PARAMETER_COUNT, ParameterStatus, PasswordEnterCfm, PasswordEnterReq, PowerSaveMode,
    PriorityLevel, PriorityLock, RebootCfm, RebootReq, Request, RunStatus, SessionFinishedNtf,
    StatusDetail, StatusOwner, StatusReply, StatusRequestCfm, StatusRequestNtf, StatusRequestReq,
    StatusType, SubState, SystemTableObject,
};
pub use notification::Notification;
pub use session::{Session, SessionEvent};
pub use slip::{Decoder, SlipError, encode};
pub use socket::{Socket, SocketError};
