use super::reader::Reader;
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// Asks the gateway to restart, section 6.5.1.
///
/// The confirm arrives before the restart, so the connection drops shortly
/// afterwards and the client redials.
#[derive(Debug, Clone, Default)]
pub struct RebootReq;

impl Request for RebootReq {
    type Confirm = RebootCfm;

    const COMMAND: Command = Command::RebootReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebootCfm;

impl Confirm for RebootCfm {
    const COMMAND: Command = Command::RebootCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        Reader::new(Self::COMMAND, data).finish()?;

        Ok(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_nothing_either_way() {
        assert!(RebootReq.write().unwrap().is_empty());
        assert!(RebootCfm::read(&[]).is_ok());
        assert!(RebootCfm::read(&[0]).is_err());
    }
}
