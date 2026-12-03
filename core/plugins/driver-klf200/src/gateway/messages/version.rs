use super::reader::Reader;
use super::{Confirm, MessageError, Request};
use crate::gateway::command::Command;

/// Asks which version of this protocol the gateway speaks, section 6.1.3.
#[derive(Debug, Clone, Default)]
pub struct GetProtocolVersionReq;

impl Request for GetProtocolVersionReq {
    type Confirm = GetProtocolVersionCfm;

    const COMMAND: Command = Command::GetProtocolVersionReq;

    fn write(&self) -> Result<Vec<u8>, MessageError> {
        Ok(Vec::new())
    }
}

/// Both halves are 16 bit, table 17.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetProtocolVersionCfm {
    pub major: u16,
    pub minor: u16,
}

impl Confirm for GetProtocolVersionCfm {
    const COMMAND: Command = Command::GetProtocolVersionCfm;

    fn read(data: &[u8]) -> Result<Self, MessageError> {
        let mut reader = Reader::new(Self::COMMAND, data);

        let confirm = Self {
            major: reader.u16()?,
            minor: reader.u16()?,
        };

        reader.finish()?;

        Ok(confirm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_halves_as_sixteen_bit() {
        let confirm = GetProtocolVersionCfm::read(&[0, 3, 0, 14]).unwrap();

        assert_eq!(confirm.major, 3);
        assert_eq!(confirm.minor, 14);
    }

    #[test]
    fn rejects_a_confirm_of_the_wrong_width() {
        assert!(GetProtocolVersionCfm::read(&[3, 14]).is_err());
    }
}
