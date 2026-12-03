use thiserror::Error;

/// Always zero, section 4.4.1.
const PROTOCOL_ID: u8 = 0;

/// The data field holds 0 to 250 bytes, section 4.2.2.
const MAX_DATA: usize = 250;

/// Length counts itself and the two command bytes on top of the data, so it
/// runs 3 to 253 for 0 to 250 bytes of data, figure 2.
const LENGTH_OVERHEAD: usize = 3;

/// Protocol id and length ahead of the command, checksum behind the data,
/// table 3.
const TRANSPORT_OVERHEAD: usize = 5;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrameError {
    #[error("data is {0} bytes, a frame carries at most {MAX_DATA}")]
    DataTooLong(usize),

    #[error("frame is {0} bytes, too short to hold a header and a checksum")]
    TooShort(usize),

    #[error("protocol id is {0}, expected {PROTOCOL_ID}")]
    BadProtocolId(u8),

    #[error("length field is {0}, outside 3 to 253")]
    BadLength(u8),

    #[error("length field announces a {declared} byte frame, got {actual}")]
    LengthMismatch { declared: usize, actual: usize },

    #[error("checksum is {actual:#04x}, computed {expected:#04x}")]
    BadChecksum { expected: u8, actual: u8 },
}

/// A gateway command frame, table 1: the command and its data, without the
/// transport layer's protocol id, length and checksum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    command: u16,
    data: Vec<u8>,
}

impl Frame {
    /// Builds a frame, rejecting data the length field could not describe.
    pub fn new(command: u16, data: Vec<u8>) -> Result<Self, FrameError> {
        if data.len() > MAX_DATA {
            return Err(FrameError::DataTooLong(data.len()));
        }

        Ok(Self { command, data })
    }

    pub fn command(&self) -> u16 {
        self.command
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Serialises to the transport layer format of table 3, ready for SLIP.
    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len() + TRANSPORT_OVERHEAD);

        out.push(PROTOCOL_ID);
        // `new` bounds the data, so this cannot truncate.
        out.push((self.data.len() + LENGTH_OVERHEAD) as u8);
        out.extend_from_slice(&self.command.to_be_bytes());
        out.extend_from_slice(&self.data);

        let checksum = checksum(&out);
        out.push(checksum);

        out
    }

    /// Parses one unpacked SLIP frame.
    pub fn read(raw: &[u8]) -> Result<Self, FrameError> {
        if raw.len() < TRANSPORT_OVERHEAD {
            return Err(FrameError::TooShort(raw.len()));
        }

        if raw[0] != PROTOCOL_ID {
            return Err(FrameError::BadProtocolId(raw[0]));
        }

        let length = raw[1];
        if !(LENGTH_OVERHEAD..=MAX_DATA + LENGTH_OVERHEAD).contains(&(length as usize)) {
            return Err(FrameError::BadLength(length));
        }

        // Length covers everything but the protocol id and the checksum.
        let declared = length as usize + 2;
        if raw.len() != declared {
            return Err(FrameError::LengthMismatch {
                declared,
                actual: raw.len(),
            });
        }

        let (body, checksum_byte) = raw.split_at(raw.len() - 1);
        let expected = checksum(body);
        let actual = checksum_byte[0];

        if expected != actual {
            return Err(FrameError::BadChecksum { expected, actual });
        }

        Ok(Self {
            command: u16::from_be_bytes([raw[2], raw[3]]),
            data: raw[4..declared - 1].to_vec(),
        })
    }
}

/// XOR of every byte from the protocol id through the last data byte,
/// section 4.4.2.
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |accumulator, byte| accumulator ^ byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GW_GET_STATE_REQ, 0x000C, carries no data.
    const GET_STATE_REQ: &[u8] = &[0x00, 0x03, 0x00, 0x0C, 0x0F];

    /// GW_PASSWORD_ENTER_CFM, 0x3001, with status 0 meaning success.
    const PASSWORD_ENTER_CFM: &[u8] = &[0x00, 0x04, 0x30, 0x01, 0x00, 0x35];

    #[test]
    fn writes_a_frame_without_data() {
        let frame = Frame::new(0x000C, Vec::new()).unwrap();
        assert_eq!(frame.write(), GET_STATE_REQ);
    }

    #[test]
    fn writes_a_frame_with_data() {
        let frame = Frame::new(0x3001, vec![0x00]).unwrap();
        assert_eq!(frame.write(), PASSWORD_ENTER_CFM);
    }

    #[test]
    fn reads_a_frame_with_data() {
        let frame = Frame::read(PASSWORD_ENTER_CFM).unwrap();
        assert_eq!(frame.command(), 0x3001);
        assert_eq!(frame.data(), &[0x00]);
    }

    #[test]
    fn round_trips_the_largest_frame() {
        let frame = Frame::new(0x1234, vec![0xAB; MAX_DATA]).unwrap();
        let raw = frame.write();

        assert_eq!(raw.len(), MAX_DATA + TRANSPORT_OVERHEAD);
        assert_eq!(raw[1], 253);
        assert_eq!(Frame::read(&raw).unwrap(), frame);
    }

    #[test]
    fn rejects_data_the_length_field_cannot_describe() {
        assert_eq!(
            Frame::new(0x1234, vec![0; MAX_DATA + 1]),
            Err(FrameError::DataTooLong(MAX_DATA + 1))
        );
    }

    #[test]
    fn rejects_a_foreign_protocol_id() {
        let mut raw = GET_STATE_REQ.to_vec();
        raw[0] = 1;

        assert_eq!(Frame::read(&raw), Err(FrameError::BadProtocolId(1)));
    }

    #[test]
    fn rejects_a_length_outside_the_defined_range() {
        let raw = [0x00, 0x02, 0x00, 0x0C, 0x0E];
        assert_eq!(Frame::read(&raw), Err(FrameError::BadLength(2)));
    }

    #[test]
    fn rejects_a_frame_that_does_not_match_its_length() {
        let mut raw = PASSWORD_ENTER_CFM.to_vec();
        raw.push(0x00);

        assert_eq!(
            Frame::read(&raw),
            Err(FrameError::LengthMismatch {
                declared: 6,
                actual: 7
            })
        );
    }

    #[test]
    fn rejects_a_corrupted_frame() {
        let mut raw = PASSWORD_ENTER_CFM.to_vec();
        raw[4] = 0x01;

        assert_eq!(
            Frame::read(&raw),
            Err(FrameError::BadChecksum {
                expected: 0x34,
                actual: 0x35
            })
        );
    }

    #[test]
    fn rejects_a_truncated_frame() {
        assert_eq!(Frame::read(&[0x00, 0x03]), Err(FrameError::TooShort(2)));
    }
}
