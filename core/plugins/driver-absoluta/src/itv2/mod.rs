//! The ITv2 protocol, as spoken over TCP to the panel on port 3064.
//!
//! A command travels out through four layers and back in through them in
//! reverse: it is numbered, given sequence numbers, length-prefixed and
//! checksummed, and finally wrapped in a frame. Each layer is a pair of free
//! functions over bytes, because the order never varies.

mod bcd;
mod bitmask;
mod client;
mod code;
mod codec;
mod crc;
mod data;
mod frame;
mod handshake;
mod messages;
mod packets;
mod socket;
mod transport;
mod varbytes;

pub use client::{Client, ClientError, Gate, Status};
pub use messages::{Incoming as Command, PartitionFlag, StatusWord, ZoneFlag};

/// Reached only by the engine's own tests, which build a status word by
/// reading one the way the panel sends it.
#[allow(unused_imports, reason = "the engine's tests read a status word")]
pub use self::{codec::Reader, messages::PartitionStatus};

#[cfg(test)]
mod tests {
    use super::data::{decode, encode};
    use super::frame::{Unframer, frame};
    use super::packets::split;
    use super::transport::{Incoming as Transported, Sequence};

    /// Sends a command down through every layer and reads it back up, which
    /// no single layer's tests can show.
    #[test]
    fn a_command_survives_the_round_trip() {
        let command = vec![0x08, 0x12, ESCAPED_IN_FRAME, 0x00, 0xFF];

        let mut outgoing = Sequence::new();
        let mut incoming = Sequence::new();

        let wire = frame(&encode(&outgoing.encode(&command)).unwrap());

        let mut unframer = Unframer::default();
        unframer.push(&wire).unwrap();

        let unframed = unframer.next_frame().expect("a whole frame");
        let message = decode(&unframed).expect("the checksum holds");

        let Ok(Transported::Message(body)) = incoming.decode(message) else {
            panic!("expected a message");
        };

        assert_eq!(split(body).unwrap(), vec![&command[..]]);
    }

    /// A byte the frame layer has to escape, so the round trip covers it.
    const ESCAPED_IN_FRAME: u8 = 0x7E;

    #[test]
    fn a_carrier_of_several_commands_survives_the_round_trip() {
        let first: &[u8] = &[0x06, 0x23, 0x01];
        let second: &[u8] = &[0x08, 0x12, 0x00];

        let mut carrier = 1571u16.to_be_bytes().to_vec();
        for command in [first, second] {
            carrier.push(command.len() as u8);
            carrier.extend_from_slice(command);
        }

        let mut outgoing = Sequence::new();
        let wire = frame(&encode(&outgoing.encode(&carrier)).unwrap());

        let mut unframer = Unframer::default();
        unframer.push(&wire).unwrap();

        let unframed = unframer.next_frame().expect("a whole frame");
        let message = decode(&unframed).expect("the checksum holds");

        let mut incoming = Sequence::new();
        let Ok(Transported::Message(body)) = incoming.decode(message) else {
            panic!("expected a message");
        };

        assert_eq!(split(body).unwrap(), vec![first, second]);
    }
}
