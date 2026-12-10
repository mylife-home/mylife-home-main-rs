//! Turning bytes into commands and back.
//!
//! The two directions carry different things, so they are different types: a
//! status is only ever read, and a request is only ever written.

use super::super::code::Code;
use super::super::codec::{CodecError, Reader, Writer};
use super::config::{Configuration, PartitionAssignment, ZoneAssignment};
use super::notifications::{AccessLevelLeadInOut, TroubleDetail};
use super::session::{
    EnterAccessLevel, OpenSession, Refusal, RequestAccess, Response, SoftwareVersion, UserActivity,
};
use super::status::{PartitionStatus, SystemCapabilities, ZoneStatus};

/// A command from the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Incoming {
    OpenSession(OpenSession),
    EndSession,
    SoftwareVersion(SoftwareVersion),
    RequestAccess(RequestAccess),
    Response(Response),
    Refusal(Refusal),
    Poll,
    SystemCapabilities(SystemCapabilities),
    PartitionStatus(PartitionStatus),
    ZoneStatus(ZoneStatus),
    Configuration(Configuration),
    PartitionAssignment(PartitionAssignment),
    ZoneAssignment(ZoneAssignment),
    TroubleDetail(TroubleDetail),
    AccessLevelLeadInOut(AccessLevelLeadInOut),

    /// A command this driver knows of but does not read.
    Opaque {
        code: Code,
        data: Vec<u8>,
    },

    /// A command number this driver does not know. The panel sends several,
    /// and none of them is a reason to drop the session.
    Unknown {
        code: u16,
        data: Vec<u8>,
    },
}

impl Incoming {
    /// The command number this arrived as, or nothing if the number is one
    /// this driver does not know.
    pub fn code(&self) -> Option<Code> {
        Some(match self {
            Self::OpenSession(_) => Code::OpenSession,
            Self::EndSession => Code::EndSession,
            Self::SoftwareVersion(_) => Code::SoftwareVersion,
            Self::RequestAccess(_) => Code::RequestAccess,
            Self::Response(_) => Code::Response,
            Self::Refusal(_) => Code::Error,
            Self::Poll => Code::Poll,
            Self::SystemCapabilities(_) => Code::SystemCapabilities,
            Self::PartitionStatus(_) => Code::PartitionStatus,
            Self::ZoneStatus(_) => Code::ZoneStatus,
            Self::Configuration(_) => Code::Configuration,
            Self::PartitionAssignment(_) => Code::PartitionAssignmentConfiguration,
            Self::ZoneAssignment(_) => Code::ZoneAssignmentConfiguration,
            Self::TroubleDetail(_) => Code::TroubleDetailNotification,
            Self::AccessLevelLeadInOut(_) => Code::AccessLevelLeadInOut,
            Self::Opaque { code, .. } => *code,
            Self::Unknown { .. } => return None,
        })
    }

    /// Reads a command, with the sequence number it carried if it had one.
    pub fn decode(bytes: &[u8]) -> Result<(Option<u8>, Self), CodecError> {
        let mut reader = Reader::new(bytes);
        let number = reader.u16()?;

        let Ok(code) = Code::try_from(number) else {
            return Ok((
                None,
                Self::Unknown {
                    code: number,
                    data: reader.rest().to_vec(),
                },
            ));
        };

        let sequence = if code.is_sequenced() {
            Some(reader.u8()?)
        } else {
            None
        };

        let start = reader.position();

        // Everything under a command is intact by the time it gets here, so
        // one the driver cannot make sense of costs that command and not the
        // connection. The bytes go to the log to be read later.
        let message = match Self::body(code, &mut reader) {
            Ok(message) => message,
            Err(error) => {
                tracing::warn!(
                    "could not read {code:?} from the panel: {error} in {}",
                    hex(bytes)
                );

                Self::Opaque {
                    code,
                    data: bytes[start..].to_vec(),
                }
            }
        };

        Ok((sequence, message))
    }

    /// Reads what follows the command number.
    fn body(code: Code, reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let message = match code {
            Code::OpenSession => Self::OpenSession(OpenSession::read(reader)?),
            Code::EndSession => Self::EndSession,
            Code::SoftwareVersion => Self::SoftwareVersion(SoftwareVersion::read(reader)?),
            Code::RequestAccess => Self::RequestAccess(RequestAccess::read(reader)?),
            Code::Response => Self::Response(Response::read(reader)?),
            Code::Error => Self::Refusal(Refusal::read(reader)?),
            Code::Poll => Self::Poll,
            Code::SystemCapabilities => Self::SystemCapabilities(SystemCapabilities::read(reader)?),
            Code::PartitionStatus => Self::PartitionStatus(PartitionStatus::read(reader)?),
            Code::ZoneStatus => Self::ZoneStatus(ZoneStatus::read(reader)?),
            Code::Configuration => Self::Configuration(Configuration::read(reader)?),
            Code::PartitionAssignmentConfiguration => {
                Self::PartitionAssignment(PartitionAssignment::read(reader)?)
            }
            Code::ZoneAssignmentConfiguration => {
                Self::ZoneAssignment(ZoneAssignment::read(reader)?)
            }
            Code::TroubleDetailNotification => Self::TroubleDetail(TroubleDetail::read(reader)?),
            Code::AccessLevelLeadInOut => {
                Self::AccessLevelLeadInOut(AccessLevelLeadInOut::read(reader)?)
            }

            code => Self::Opaque {
                code,
                data: reader.rest().to_vec(),
            },
        };

        reader.finish()?;

        Ok(message)
    }
}

/// Bytes as hex, for a command the driver could not read.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}

/// A command to the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outgoing {
    OpenSession(OpenSession),
    EndSession,
    SoftwareVersion(SoftwareVersion),
    RequestAccess(RequestAccess),
    EnterAccessLevel(EnterAccessLevel),
    Response(Response),
    UserActivity(UserActivity),

    /// Asks the panel for something. The body is the command number asked
    /// for followed by its arguments, which the command's own request
    /// builder produces.
    Request(Vec<u8>),
}

impl Outgoing {
    pub fn code(&self) -> Code {
        match self {
            Self::OpenSession(_) => Code::OpenSession,
            Self::EndSession => Code::EndSession,
            Self::SoftwareVersion(_) => Code::SoftwareVersion,
            Self::RequestAccess(_) => Code::RequestAccess,
            Self::EnterAccessLevel(_) => Code::EnterAccessLevel,
            Self::Response(_) => Code::Response,
            Self::UserActivity(_) => Code::UserActivity,
            Self::Request(_) => Code::Request,
        }
    }

    /// Writes the command, with a sequence number for those that carry one.
    pub fn encode(&self, sequence: Option<u8>) -> Result<Vec<u8>, CodecError> {
        let code = self.code();
        let mut writer = Writer::new();

        writer.u16(code.number());

        if code.is_sequenced() {
            writer.u8(sequence.unwrap_or_default());
        }

        match self {
            Self::OpenSession(session) => session.write(&mut writer),
            Self::EndSession => {}
            Self::SoftwareVersion(version) => version.write(&mut writer),
            Self::RequestAccess(access) => access.write(&mut writer)?,
            Self::EnterAccessLevel(level) => level.write(&mut writer)?,
            Self::Response(response) => response.write(&mut writer),
            Self::UserActivity(activity) => activity.write(&mut writer)?,
            Self::Request(body) => {
                writer.bytes(body);
            }
        }

        Ok(writer.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::super::session::ResponseCode;
    use super::*;

    #[test]
    fn writes_a_sequence_number_only_where_one_belongs() {
        let sequenced = Outgoing::OpenSession(OpenSession::ours())
            .encode(Some(7))
            .unwrap();
        assert_eq!(&sequenced[0..2], &1546u16.to_be_bytes());
        assert_eq!(sequenced[2], 7);

        let plain = Outgoing::EndSession.encode(Some(7)).unwrap();
        assert_eq!(plain, 1547u16.to_be_bytes());
    }

    /// The panel takes this, and not the protocol's own poll, as a sign of
    /// life. The bytes are the ones the reference client sends: no
    /// partition, kind 4, and no access code field at all.
    #[test]
    fn writes_the_keepalive_the_panel_expects() {
        let written = Outgoing::UserActivity(UserActivity::keep_alive())
            .encode(Some(9))
            .unwrap();

        assert_eq!(written, [0x09, 0x12, 9, 0x00, 4]);
    }

    #[test]
    fn reads_back_a_session_it_wrote() {
        let session = OpenSession::ours();
        let written = Outgoing::OpenSession(session.clone())
            .encode(Some(3))
            .unwrap();

        assert_eq!(
            Incoming::decode(&written).unwrap(),
            (Some(3), Incoming::OpenSession(session))
        );
    }

    #[test]
    fn reads_back_a_response_it_wrote() {
        let response = Response {
            sequence: 9,
            code: ResponseCode::Success,
        };

        let written = Outgoing::Response(response).encode(None).unwrap();

        assert_eq!(
            Incoming::decode(&written).unwrap(),
            (None, Incoming::Response(response))
        );
    }

    #[test]
    fn wraps_a_request_around_what_it_asks_for() {
        let body = PartitionStatus::request(&[1]).unwrap();
        let written = Outgoing::Request(body.clone()).encode(Some(4)).unwrap();

        assert_eq!(&written[0..2], &2048u16.to_be_bytes());
        assert_eq!(written[2], 4);
        assert_eq!(&written[3..], &body[..]);
    }

    #[test]
    fn reads_a_command_it_knows_of_but_does_not_interpret() {
        let mut data = 578u16.to_be_bytes().to_vec();
        data.extend_from_slice(&[0x01, 0x02]);

        assert_eq!(
            Incoming::decode(&data).unwrap(),
            (
                None,
                Incoming::Opaque {
                    code: Code::ZoneStatusChangeNotification,
                    data: vec![0x01, 0x02]
                }
            )
        );
    }

    #[test]
    fn names_the_command_it_arrived_as() {
        assert_eq!(Incoming::Poll.code(), Some(Code::Poll));
        assert_eq!(
            Incoming::Unknown {
                code: 544,
                data: Vec::new()
            }
            .code(),
            None
        );
    }

    #[test]
    fn reads_a_command_number_it_does_not_know() {
        let data = [0x02, 0x20, 0xAA];

        assert_eq!(
            Incoming::decode(&data).unwrap(),
            (
                None,
                Incoming::Unknown {
                    code: 544,
                    data: vec![0xAA]
                }
            )
        );
    }

    #[test]
    fn keeps_a_command_it_cannot_read_as_it_came() {
        // A response is two bytes, so a third is not part of it. The
        // connection is no worse for it, so the command comes back whole
        // rather than as an error.
        let mut data = 1282u16.to_be_bytes().to_vec();
        data.extend_from_slice(&[0x07, 0x00, 0xFF]);

        assert_eq!(
            Incoming::decode(&data).unwrap(),
            (
                None,
                Incoming::Opaque {
                    code: Code::Response,
                    data: vec![0x07, 0x00, 0xFF]
                }
            )
        );
    }
}
