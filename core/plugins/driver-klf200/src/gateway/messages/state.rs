use super::reader::Reader;
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// What the gateway is doing, table 20.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayState {
    Test,
    GatewayWithoutNodes,
    GatewayWithNodes,
    BeaconUnconfigured,
    BeaconConfigured,
    Reserved(u8),
}

impl From<u8> for GatewayState {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Test,
            1 => Self::GatewayWithoutNodes,
            2 => Self::GatewayWithNodes,
            3 => Self::BeaconUnconfigured,
            4 => Self::BeaconConfigured,
            value => Self::Reserved(value),
        }
    }
}

/// What the gateway is busy with, table 21. Defined only while the state is
/// [`GatewayState::GatewayWithoutNodes`] or [`GatewayState::GatewayWithNodes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubState {
    Idle,
    ConfigurationService,
    SceneConfiguration,
    InformationServiceConfiguration,
    ContactInputConfiguration,
    CommandHandler,
    ActivateGroupHandler,
    ActivateSceneHandler,
    Reserved(u8),
}

impl From<u8> for SubState {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::Idle,
            0x01 => Self::ConfigurationService,
            0x02 => Self::SceneConfiguration,
            0x03 => Self::InformationServiceConfiguration,
            0x04 => Self::ContactInputConfiguration,
            0x80 => Self::CommandHandler,
            0x81 => Self::ActivateGroupHandler,
            0x82 => Self::ActivateSceneHandler,
            value => Self::Reserved(value),
        }
    }
}

/// Asks what the gateway is doing. Also the ping of section 4.1, which is
/// what keeps an otherwise idle connection from being closed.
#[derive(Debug, Clone, Default)]
pub struct GetStateReq;

impl Request for GetStateReq {
    type Confirm = GetStateCfm;

    const COMMAND: Command = Command::GetStateReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetStateCfm {
    pub state: GatewayState,
    pub sub_state: SubState,
    /// Reserved by table 19, carried as it arrived.
    pub state_data: [u8; 4],
}

impl Confirm for GetStateCfm {
    const COMMAND: Command = Command::GetStateCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let confirm = Self {
            state: GatewayState::from(reader.u8()?),
            sub_state: SubState::from(reader.u8()?),
            state_data: reader.array()?,
        };

        reader.finish()?;

        Ok(confirm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_for_the_state_with_no_data() {
        assert!(GetStateReq.write().unwrap().is_empty());
    }

    #[test]
    fn reads_a_gateway_at_rest() {
        let confirm = GetStateCfm::read(&[2, 0, 0, 0, 0, 0]).unwrap();

        assert_eq!(confirm.state, GatewayState::GatewayWithNodes);
        assert_eq!(confirm.sub_state, SubState::Idle);
    }

    #[test]
    fn reads_a_gateway_running_a_command() {
        let confirm = GetStateCfm::read(&[2, 0x80, 1, 2, 3, 4]).unwrap();

        assert_eq!(confirm.sub_state, SubState::CommandHandler);
        assert_eq!(confirm.state_data, [1, 2, 3, 4]);
    }

    #[test]
    fn carries_values_the_tables_reserve() {
        let confirm = GetStateCfm::read(&[9, 0x40, 0, 0, 0, 0]).unwrap();

        assert_eq!(confirm.state, GatewayState::Reserved(9));
        assert_eq!(confirm.sub_state, SubState::Reserved(0x40));
    }

    #[test]
    fn rejects_a_confirm_that_is_too_short() {
        assert!(matches!(
            GetStateCfm::read(&[2, 0]),
            Err(MessageError::Truncated { .. })
        ));
    }
}
