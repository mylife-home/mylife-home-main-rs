//! Several commands can share one message. Only the panel does this, so this
//! layer reads and never writes.

use thiserror::Error;

use super::data::read_length;

/// The command number that marks a message carrying others.
const MULTIPLE_PACKETS: u16 = 1571;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PacketsError {
    #[error("a packet announces {announced} bytes, {available} are there")]
    Truncated { announced: usize, available: usize },
}

/// Splits a message into the commands it carries.
///
/// A message that is not a carrier is one command, so this always returns at
/// least one.
pub fn split(message: &[u8]) -> Result<Vec<&[u8]>, PacketsError> {
    if message.len() < 2 || u16::from_be_bytes([message[0], message[1]]) != MULTIPLE_PACKETS {
        return Ok(vec![message]);
    }

    let mut packets = Vec::new();
    let mut rest = &message[2..];

    while !rest.is_empty() {
        let (announced, header) = read_length(rest);
        let body = &rest[header..];

        if body.len() < announced {
            return Err(PacketsError::Truncated {
                announced,
                available: body.len(),
            });
        }

        packets.push(&body[..announced]);
        rest = &body[announced..];
    }

    Ok(packets)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carrier(packets: &[&[u8]]) -> Vec<u8> {
        let mut out = MULTIPLE_PACKETS.to_be_bytes().to_vec();

        for packet in packets {
            out.push(packet.len() as u8);
            out.extend_from_slice(packet);
        }

        out
    }

    #[test]
    fn leaves_a_single_command_alone() {
        assert_eq!(
            split(&[0x02, 0x01, 0xAA]).unwrap(),
            vec![&[0x02, 0x01, 0xAA]]
        );
    }

    #[test]
    fn leaves_a_message_too_short_to_be_a_carrier_alone() {
        assert_eq!(split(&[0x06]).unwrap(), vec![&[0x06][..]]);
    }

    #[test]
    fn splits_a_carrier_into_its_commands() {
        let message = carrier(&[&[0x01, 0x02], &[0x03], &[0x04, 0x05, 0x06]]);

        assert_eq!(
            split(&message).unwrap(),
            vec![&[0x01, 0x02][..], &[0x03][..], &[0x04, 0x05, 0x06][..]]
        );
    }

    #[test]
    fn splits_a_carrier_holding_one_command() {
        assert_eq!(split(&carrier(&[&[0x01]])).unwrap(), vec![&[0x01][..]]);
    }

    #[test]
    fn refuses_a_packet_the_carrier_does_not_hold() {
        let mut message = carrier(&[&[0x01, 0x02]]);
        message.truncate(message.len() - 1);

        assert_eq!(
            split(&message),
            Err(PacketsError::Truncated {
                announced: 2,
                available: 1
            })
        );
    }
}
