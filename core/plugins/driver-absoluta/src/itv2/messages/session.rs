//! Opening, holding and closing a session.

use super::super::bcd;
use super::super::codec::{CodecError, Reader, Writer};
use super::super::varbytes::VarBytes;

/// How the panel answered a command that carried a sequence number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseCode {
    Success,
    InvalidIdentifier,
    UnsupportedEncryptionType,
    InvalidAccessCode,
    InvalidPartition,
    NoTroublesOfThatType,
    NoAlarmsFound,
    Other(u8),
}

impl From<u8> for ResponseCode {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Success,
            1 => Self::InvalidIdentifier,
            3 => Self::UnsupportedEncryptionType,
            17 => Self::InvalidAccessCode,
            20 => Self::InvalidPartition,
            26 => Self::NoTroublesOfThatType,
            27 => Self::NoAlarmsFound,
            value => Self::Other(value),
        }
    }
}

impl ResponseCode {
    pub fn number(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::InvalidIdentifier => 1,
            Self::UnsupportedEncryptionType => 3,
            Self::InvalidAccessCode => 17,
            Self::InvalidPartition => 20,
            Self::NoTroublesOfThatType => 26,
            Self::NoAlarmsFound => 27,
            Self::Other(value) => value,
        }
    }
}

/// Why the panel refused a command outright.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidArgument,
    UnknownCommand,
    WebAppConnected,
    Other(u8),
}

impl From<u8> for ErrorCode {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::InvalidArgument,
            2 => Self::UnknownCommand,
            9 => Self::WebAppConnected,
            value => Self::Other(value),
        }
    }
}

/// Opens a session. Both sides send one and answer the other's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSession {
    pub vendor: u8,
    pub device_id: u16,
    /// Two bytes of packed digits.
    pub software_version: [u8; 2],
    pub protocol_version: [u8; 2],
    pub tx_size: u16,
    pub rx_size: u16,
    /// Always one.
    pub unused: u16,
    /// Zero for a session in the clear, which is the only kind this speaks.
    pub encryption: u8,
}

impl OpenSession {
    /// What this driver announces itself as.
    pub fn ours() -> Self {
        Self {
            vendor: 143,
            device_id: 0,
            software_version: [0x01, 0x00],
            protocol_version: [0x02, 0x03],
            tx_size: 50,
            rx_size: 1024,
            unused: 1,
            encryption: 0,
        }
    }

    pub fn write(&self, writer: &mut Writer) {
        writer
            .u8(self.vendor)
            .u16(self.device_id)
            .bytes(&self.software_version)
            .bytes(&self.protocol_version)
            .u16(self.tx_size)
            .u16(self.rx_size)
            .u16(self.unused)
            .u8(self.encryption);
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            vendor: reader.u8()?,
            device_id: reader.u16()?,
            software_version: reader.array()?,
            protocol_version: reader.array()?,
            tx_size: reader.u16()?,
            rx_size: reader.u16()?,
            unused: reader.u16()?,
            encryption: reader.u8()?,
        })
    }
}

/// Identifies the caller. Both sides send one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestAccess {
    /// Packed digits.
    pub identifier: VarBytes,
}

impl RequestAccess {
    /// What this driver identifies itself as, which the panel accepts from
    /// anyone.
    pub fn ours() -> Self {
        Self {
            identifier: VarBytes::new(bcd::encode("00000000").expect("eight digits")),
        }
    }

    /// The digits it holds.
    pub fn digits(&self) -> String {
        bcd::decode(self.identifier.bytes())
    }

    pub fn write(&self, writer: &mut Writer) -> Result<(), CodecError> {
        writer.var_bytes(&self.identifier)?;

        Ok(())
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            identifier: reader.var_bytes()?,
        })
    }
}

/// Software version, exchanged both ways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoftwareVersion {
    /// Eleven bytes of packed digits.
    pub version: [u8; 11],
}

impl SoftwareVersion {
    /// The version the reference client announces, which the panel expects.
    pub fn ours() -> Self {
        let digits = bcd::encode("3500001E02030000010301").expect("twenty-two digits");

        Self {
            version: digits.try_into().expect("eleven bytes"),
        }
    }

    /// The digits it holds, which is how a version is read out.
    pub fn digits(&self) -> String {
        bcd::decode(&self.version)
    }

    pub fn write(&self, writer: &mut Writer) {
        writer.bytes(&self.version);
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            version: reader.array()?,
        })
    }
}

/// The user access level, which is the one a reading client needs. The panel
/// also has installer levels, which this driver never enters.
const USER_LEVEL: u8 = 2;

/// The access code field holds three bytes, so six packed digits.
const ACCESS_CODE_DIGITS: usize = 6;

/// Raises the session to an access level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnterAccessLevel {
    pub partition: VarBytes,
    pub level: u8,
    /// Packed digits.
    pub access_code: VarBytes,
}

impl EnterAccessLevel {
    /// Enters the user level with an access code.
    ///
    /// The field is a fixed six digits, so a shorter code is padded on the
    /// left with `A`, a nibble that is not a digit.
    pub fn user(code: &str) -> Option<Self> {
        let trimmed: String = code.chars().take(ACCESS_CODE_DIGITS).collect();
        let padded = format!("{:A>width$}", trimmed, width = ACCESS_CODE_DIGITS);

        Some(Self {
            partition: VarBytes::default(),
            level: USER_LEVEL,
            access_code: VarBytes::new(bcd::encode(&padded)?),
        })
    }

    pub fn write(&self, writer: &mut Writer) -> Result<(), CodecError> {
        writer.var_bytes(&self.partition)?;
        writer.u8(self.level);
        writer.var_bytes(&self.access_code)?;

        Ok(())
    }
}

/// Tells the panel that someone is still there.
///
/// This panel does not take the protocol's own poll as a sign of life: the
/// reference client sends a user activity instead, every five seconds that
/// it has had nothing else to say, and the session is dropped without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserActivity {
    pub kind: u8,
}

impl UserActivity {
    /// The kind of activity that means "still here".
    const KEEP_ALIVE: u8 = 4;

    pub fn keep_alive() -> Self {
        Self {
            kind: Self::KEEP_ALIVE,
        }
    }

    pub fn write(&self, writer: &mut Writer) -> Result<(), CodecError> {
        // No partition, this being about the session rather than any one of
        // them, and no access code at all: the reference leaves the field
        // off the wire rather than sending it empty.
        writer.var_bytes(&VarBytes::default())?;
        writer.u8(self.kind);

        Ok(())
    }
}

/// The answer to a command that carried a sequence number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Response {
    /// The sequence number of the command this answers.
    pub sequence: u8,
    pub code: ResponseCode,
}

impl Response {
    pub fn write(&self, writer: &mut Writer) {
        writer.u8(self.sequence).u8(self.code.number());
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            sequence: reader.u8()?,
            code: ResponseCode::from(reader.u8()?),
        })
    }
}

/// The panel refusing a command outright, rather than answering it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub command: u16,
    pub code: ErrorCode,
}

impl Refusal {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            command: reader.u16()?,
            code: ErrorCode::from(reader.u8()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_session_this_driver_opens() {
        let mut writer = Writer::new();
        OpenSession::ours().write(&mut writer);
        let written = writer.finish();

        assert_eq!(written.len(), 14);
        assert_eq!(written[0], 143);
        assert_eq!(&written[3..5], &[0x01, 0x00]);
        assert_eq!(&written[5..7], &[0x02, 0x03]);
        assert_eq!(written[13], 0);
    }

    #[test]
    fn reads_back_a_session_it_wrote() {
        let session = OpenSession::ours();

        let mut writer = Writer::new();
        session.write(&mut writer);
        let written = writer.finish();

        let mut reader = Reader::new(&written);
        assert_eq!(OpenSession::read(&mut reader).unwrap(), session);
        assert!(reader.finish().is_ok());
    }

    #[test]
    fn identifies_itself_as_eight_zero_digits() {
        assert_eq!(RequestAccess::ours().identifier.bytes(), &[0, 0, 0, 0]);
    }

    #[test]
    fn announces_the_version_the_panel_expects() {
        assert_eq!(
            SoftwareVersion::ours().version,
            [
                0x35, 0x00, 0x00, 0x1E, 0x02, 0x03, 0x00, 0x00, 0x01, 0x03, 0x01
            ]
        );
    }

    #[test]
    fn reads_out_the_digits_it_carries() {
        assert_eq!(SoftwareVersion::ours().digits(), "3500001E02030000010301");
        assert_eq!(RequestAccess::ours().digits(), "00000000");
    }

    #[test]
    fn pads_a_short_access_code_on_the_left() {
        let level = EnterAccessLevel::user("1234").unwrap();

        assert_eq!(level.access_code.bytes(), &[0xAA, 0x12, 0x34]);
        assert_eq!(level.level, USER_LEVEL);
    }

    #[test]
    fn leaves_a_full_access_code_alone() {
        let level = EnterAccessLevel::user("123456").unwrap();

        assert_eq!(level.access_code.bytes(), &[0x12, 0x34, 0x56]);
    }

    #[test]
    fn cuts_an_access_code_that_is_too_long() {
        let level = EnterAccessLevel::user("1234567890").unwrap();

        assert_eq!(level.access_code.bytes(), &[0x12, 0x34, 0x56]);
    }

    #[test]
    fn refuses_an_access_code_that_is_not_digits() {
        assert_eq!(EnterAccessLevel::user("12ZZ34"), None);
    }

    #[test]
    fn reads_the_codes_the_panel_answers_with() {
        assert_eq!(ResponseCode::from(0), ResponseCode::Success);
        assert_eq!(ResponseCode::from(17), ResponseCode::InvalidAccessCode);
        assert_eq!(ResponseCode::from(99), ResponseCode::Other(99));
        assert_eq!(ResponseCode::from(17).number(), 17);
    }

    #[test]
    fn reads_a_response() {
        let data = [7, 0];
        let mut reader = Reader::new(&data);

        assert_eq!(
            Response::read(&mut reader).unwrap(),
            Response {
                sequence: 7,
                code: ResponseCode::Success
            }
        );
    }

    #[test]
    fn reads_a_refusal() {
        let data = [0x08, 0x00, 2];
        let mut reader = Reader::new(&data);

        assert_eq!(
            Refusal::read(&mut reader).unwrap(),
            Refusal {
                command: 2048,
                code: ErrorCode::UnknownCommand
            }
        );
    }
}
