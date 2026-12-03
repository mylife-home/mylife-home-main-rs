//! Length and checksum: a message is prefixed with its own length and
//! followed by a CRC over both.

use thiserror::Error;

use super::crc::checksum;

/// The length counts the checksum, so the smallest message carries two bytes.
const MIN_LENGTH: usize = 4;

/// The length is held in fifteen bits.
const MAX_LENGTH: usize = 32767;

/// A length of 128 or more is written in two bytes, flagged by the top bit.
const LONG: u8 = 0x80;

/// The width of the checksum, which the length counts.
const CHECKSUM: usize = 2;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DataError {
    #[error("a message of {0} bytes does not fit the length field")]
    BadLength(usize),

    #[error("a message needs at least 5 bytes, got {0}")]
    TooShort(usize),

    #[error("the length field announces {announced} bytes, {available} are there")]
    Truncated { announced: usize, available: usize },

    #[error("checksum is {actual:#06x}, computed {expected:#06x}")]
    BadChecksum { expected: u16, actual: u16 },
}

/// Prefixes a message with its length and appends the checksum.
pub fn encode(message: &[u8]) -> Result<Vec<u8>, DataError> {
    let length = message.len() + CHECKSUM;

    if !(MIN_LENGTH..=MAX_LENGTH).contains(&length) {
        return Err(DataError::BadLength(message.len()));
    }

    let mut out = Vec::with_capacity(length + 2);

    if length <= 127 {
        out.push(length as u8);
    } else {
        out.extend_from_slice(&((length as u16) | u16::from(LONG) << 8).to_be_bytes());
    }

    out.extend_from_slice(message);

    // The checksum covers the length field as well as the message.
    let checksum = checksum(&out);
    out.extend_from_slice(&checksum.to_be_bytes());

    Ok(out)
}

/// Reads the length, checks the checksum and hands back the message.
///
/// Bytes beyond the announced length are left alone, as the reference client
/// leaves them.
pub fn decode(bytes: &[u8]) -> Result<&[u8], DataError> {
    if bytes.len() < 5 {
        return Err(DataError::TooShort(bytes.len()));
    }

    let (announced, header) = read_length(bytes);
    let body = &bytes[header..];

    if body.len() < announced {
        return Err(DataError::Truncated {
            announced,
            available: body.len(),
        });
    }

    let message = &body[..announced - CHECKSUM];
    let actual = u16::from_be_bytes([body[announced - 2], body[announced - 1]]);
    let expected = checksum(&bytes[..header + announced - CHECKSUM]);

    if expected != actual {
        return Err(DataError::BadChecksum { expected, actual });
    }

    Ok(message)
}

/// The announced length and how many bytes held it.
///
/// One byte under 128, otherwise two with the top bit of the first set.
pub fn read_length(bytes: &[u8]) -> (usize, usize) {
    if bytes[0] & LONG == 0 {
        (usize::from(bytes[0]), 1)
    } else {
        (
            usize::from(bytes[0] & !LONG) << 8 | usize::from(bytes[1]),
            2,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_short_length_in_one_byte() {
        let encoded = encode(&[1, 2, 3]).unwrap();

        assert_eq!(encoded[0], 5);
        assert_eq!(&encoded[1..4], &[1, 2, 3]);
        assert_eq!(encoded.len(), 6);
    }

    #[test]
    fn writes_a_long_length_in_two_bytes_with_the_flag() {
        let encoded = encode(&[0; 200]).unwrap();

        assert_eq!(encoded[0] & LONG, LONG);
        assert_eq!(
            usize::from(encoded[0] & !LONG) << 8 | usize::from(encoded[1]),
            202
        );
        assert_eq!(encoded.len(), 204);
    }

    #[test]
    fn reads_back_what_it_writes() {
        for size in [2, 3, 125, 126, 300, 1000] {
            let message: Vec<u8> = (0..size).map(|index| index as u8).collect();
            assert_eq!(decode(&encode(&message).unwrap()).unwrap(), message);
        }
    }

    #[test]
    fn covers_the_length_field_with_the_checksum() {
        let mut encoded = encode(&[1, 2, 3]).unwrap();
        encoded[0] = 6;

        assert!(matches!(
            decode(&encoded),
            Err(DataError::Truncated { .. } | DataError::BadChecksum { .. })
        ));
    }

    #[test]
    fn refuses_a_message_whose_checksum_does_not_match() {
        let mut encoded = encode(&[1, 2, 3]).unwrap();
        encoded[2] ^= 0xFF;

        assert!(matches!(
            decode(&encoded),
            Err(DataError::BadChecksum { .. })
        ));
    }

    #[test]
    fn refuses_a_message_shorter_than_a_header() {
        assert_eq!(decode(&[1, 2, 3]), Err(DataError::TooShort(3)));
    }

    #[test]
    fn refuses_a_message_cut_short() {
        let mut encoded = encode(&[0; 20]).unwrap();
        encoded.truncate(10);

        assert!(matches!(decode(&encoded), Err(DataError::Truncated { .. })));
    }

    #[test]
    fn refuses_a_message_the_length_field_cannot_describe() {
        assert_eq!(encode(&[1]), Err(DataError::BadLength(1)));
        assert_eq!(
            encode(&vec![0; MAX_LENGTH]),
            Err(DataError::BadLength(MAX_LENGTH))
        );
    }

    #[test]
    fn leaves_bytes_beyond_the_announced_length() {
        let mut encoded = encode(&[1, 2, 3]).unwrap();
        encoded.extend_from_slice(&[0xAA, 0xBB]);

        assert_eq!(decode(&encoded).unwrap(), &[1, 2, 3]);
    }
}
