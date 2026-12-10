//! Sequence numbers: each side counts its own messages and echoes back the
//! last it heard from the other.

use thiserror::Error;

/// Sequence numbers run 1 to 255 once a session is under way. Zero is kept
/// for the first message of a session, which asks the peer to start over.
const RESET: u8 = 0;

/// The two sequence bytes, with nothing behind them, acknowledge without
/// saying anything.
const ACK_LENGTH: usize = 2;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransportError {
    #[error("a message of {0} bytes carries neither an acknowledgement nor a command")]
    BadLength(usize),

    #[error("the panel asked to start over, but the session is already under way")]
    UnexpectedReset,

    #[error("the panel numbered a message {got}, expecting {expected}")]
    WrongSequence { got: u8, expected: u8 },

    #[error("the panel acknowledged {got}, having been sent {current} and {previous}")]
    WrongAcknowledgement { got: u8, current: u8, previous: u8 },
}

/// What arrived.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming<'a> {
    /// The panel acknowledged without saying anything.
    Acknowledgement,

    /// The panel repeated a message already handled, so this one is spent.
    Repeat,

    Message(&'a [u8]),
}

/// Both sides' counters for one session.
#[derive(Debug, Default)]
pub struct Sequence {
    local: u8,
    previous_local: u8,
    remote: u8,
    /// The last number echoed back to the panel, so it knows what has been
    /// taken.
    acknowledged: Option<u8>,
    /// The last number of ours the panel echoed back.
    acknowledged_by_panel: Option<u8>,
    /// Nothing has been sent or received yet, so a zero is expected.
    first: bool,
}

impl Sequence {
    pub fn new() -> Self {
        Self {
            local: RESET,
            previous_local: RESET,
            remote: RESET,
            acknowledged: None,
            acknowledged_by_panel: None,
            first: true,
        }
    }

    /// Puts the sequence bytes in front of a message.
    ///
    /// An empty message is a bare acknowledgement and does not consume a
    /// number, so the panel does not take it for a new command.
    pub fn encode(&mut self, message: &[u8]) -> Vec<u8> {
        if !message.is_empty() && !self.first {
            self.previous_local = self.local;
            self.local = next(self.local);
        }

        self.first = false;

        self.repeat(message)
    }

    /// Numbers a message as the one already sent rather than as a new one.
    ///
    /// Both sides repeat what the other has not acknowledged, and this is
    /// that from this side. The acknowledgement it carries is brought up to
    /// date, because the panel refuses a message acknowledging more than one
    /// of its own behind.
    pub fn repeat(&mut self, message: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(message.len() + ACK_LENGTH);

        out.push(self.local);
        out.push(self.remote);
        out.extend_from_slice(message);

        self.acknowledged = Some(self.remote);

        out
    }

    /// Whether the panel is owed an acknowledgement of something received.
    ///
    /// Anything sent carries one, so this only matters when there is nothing
    /// else to say.
    pub fn owes_acknowledgement(&self) -> bool {
        !self.first && self.acknowledged != Some(self.remote)
    }

    /// Whether the panel has caught up with the last command sent.
    ///
    /// It carries one command at a time: numbering a second before the
    /// first comes back makes it restart the session. The reference keeps a
    /// queue for this; here the caller simply waits.
    pub fn ready_for_command(&self) -> bool {
        self.first || self.acknowledged_by_panel == Some(self.local)
    }

    /// Checks the sequence bytes and hands back what is behind them.
    pub fn decode<'a>(&mut self, bytes: &'a [u8]) -> Result<Incoming<'a>, TransportError> {
        if bytes.len() != ACK_LENGTH && bytes.len() < 4 {
            return Err(TransportError::BadLength(bytes.len()));
        }

        let theirs = bytes[0];
        let mine = bytes[1];
        let message = &bytes[ACK_LENGTH..];
        let acknowledgement = message.is_empty();

        let outcome = self.check(acknowledgement, theirs, mine, message);

        // The reference updates its counters whatever the outcome, so a
        // message it rejects still moves the session on.
        if !acknowledgement {
            self.remote = theirs;
        }

        self.acknowledged_by_panel = Some(mine);
        self.first = false;

        outcome
    }

    fn check<'a>(
        &self,
        acknowledgement: bool,
        theirs: u8,
        mine: u8,
        message: &'a [u8],
    ) -> Result<Incoming<'a>, TransportError> {
        if !acknowledgement {
            if theirs == RESET {
                if !self.first {
                    return Err(TransportError::UnexpectedReset);
                }
            } else if theirs == self.remote {
                return Ok(Incoming::Repeat);
            } else if theirs != next(self.remote) {
                return Err(TransportError::WrongSequence {
                    got: theirs,
                    expected: next(self.remote),
                });
            }
        }

        if mine != self.local && mine != self.previous_local {
            return Err(TransportError::WrongAcknowledgement {
                got: mine,
                current: self.local,
                previous: self.previous_local,
            });
        }

        if acknowledgement {
            Ok(Incoming::Acknowledgement)
        } else {
            Ok(Incoming::Message(message))
        }
    }
}

/// Numbers the commands that expect an answer, so an answer can be paired
/// with what asked for it.
///
/// Counted apart from the transport's own numbering: that one counts
/// messages on the wire, this one counts commands that are waiting.
#[derive(Debug, Default)]
pub struct AppSequence(u8);

impl AppSequence {
    pub fn next_number(&mut self) -> u8 {
        self.0 = next(self.0);
        self.0
    }
}

/// The number after this one, wrapping to 1 rather than back to the reset.
fn next(number: u8) -> u8 {
    if number < u8::MAX { number + 1 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The panel restarts the session if a second command is numbered
    /// before it has acknowledged the first, so the caller has to wait.
    #[test]
    fn holds_a_command_back_until_the_panel_has_acknowledged_the_last() {
        let mut sequence = Sequence::new();

        assert!(sequence.ready_for_command());

        sequence.encode(&[1, 2]);
        sequence.decode(&[1, 0, 9, 9]).unwrap();
        sequence.encode(&[1, 2]);

        // Numbered 1, and the panel is still acknowledging 0.
        assert!(!sequence.ready_for_command());

        sequence.decode(&[2, 1, 9, 9]).unwrap();

        assert!(sequence.ready_for_command());
    }

    #[test]
    fn counts_from_one_after_the_first_message() {
        let mut sequence = Sequence::new();

        assert_eq!(sequence.encode(&[1, 2])[0], 0);
        assert_eq!(sequence.encode(&[1, 2])[0], 1);
        assert_eq!(sequence.encode(&[1, 2])[0], 2);
    }

    #[test]
    fn wraps_past_the_top_without_reaching_the_reset() {
        assert_eq!(next(254), 255);
        assert_eq!(next(255), 1);
    }

    #[test]
    fn an_acknowledgement_does_not_consume_a_number() {
        let mut sequence = Sequence::new();

        sequence.encode(&[1, 2]);
        sequence.encode(&[1, 2]);
        assert_eq!(sequence.local, 1);

        assert_eq!(sequence.encode(&[])[0], 1);
        assert_eq!(sequence.local, 1);
    }

    #[test]
    fn echoes_back_the_last_number_heard() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        sequence.decode(&[1, 0, 9, 9]).unwrap();
        assert_eq!(sequence.encode(&[1, 2])[1], 1);

        sequence.decode(&[2, 1, 9, 9]).unwrap();
        assert_eq!(sequence.encode(&[1, 2])[1], 2);
    }

    /// Sending first clears the first-message flag, so the panel's opening
    /// message is numbered one rather than being a reset of its own.
    #[test]
    fn expects_the_panel_to_start_at_one_once_something_has_been_sent() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        assert_eq!(
            sequence.decode(&[0, 0, 9, 9]),
            Err(TransportError::UnexpectedReset)
        );
    }

    #[test]
    fn accepts_a_reset_before_anything_has_been_sent() {
        let mut sequence = Sequence::new();

        assert_eq!(
            sequence.decode(&[0, 0, 9, 9]),
            Ok(Incoming::Message(&[9, 9]))
        );
    }

    #[test]
    fn reads_a_message_behind_the_sequence_bytes() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        assert_eq!(
            sequence.decode(&[1, 0, 0xAA, 0xBB]),
            Ok(Incoming::Message(&[0xAA, 0xBB]))
        );
    }

    #[test]
    fn reads_a_bare_acknowledgement() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        assert_eq!(sequence.decode(&[0, 0]), Ok(Incoming::Acknowledgement));
    }

    #[test]
    fn passes_over_a_message_it_has_already_handled() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        sequence.decode(&[1, 0, 0xAA, 0xBB]).unwrap();

        assert_eq!(sequence.decode(&[1, 0, 0xAA, 0xBB]), Ok(Incoming::Repeat));
    }

    #[test]
    fn refuses_a_number_that_skips_one() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);
        sequence.decode(&[1, 0, 0xAA, 0xBB]).unwrap();

        assert_eq!(
            sequence.decode(&[3, 0, 0xAA, 0xBB]),
            Err(TransportError::WrongSequence {
                got: 3,
                expected: 2
            })
        );
    }

    #[test]
    fn refuses_a_reset_once_the_session_is_under_way() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);
        sequence.decode(&[1, 0, 0xAA, 0xBB]).unwrap();

        assert_eq!(
            sequence.decode(&[0, 0, 0xAA, 0xBB]),
            Err(TransportError::UnexpectedReset)
        );
    }

    #[test]
    fn refuses_an_acknowledgement_of_something_never_sent() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        assert_eq!(
            sequence.decode(&[1, 7, 0xAA, 0xBB]),
            Err(TransportError::WrongAcknowledgement {
                got: 7,
                current: 0,
                previous: 0
            })
        );
    }

    #[test]
    fn accepts_an_acknowledgement_of_the_message_before_last() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);
        sequence.encode(&[1, 2]);

        // Still acknowledging the first while the second is in flight.
        assert!(sequence.decode(&[1, 0, 0xAA, 0xBB]).is_ok());
    }

    #[test]
    fn numbers_commands_from_one_and_wraps_past_the_top() {
        let mut sequence = AppSequence::default();

        assert_eq!(sequence.next_number(), 1);
        assert_eq!(sequence.next_number(), 2);

        sequence.0 = 255;
        assert_eq!(sequence.next_number(), 1);
    }

    #[test]
    fn owes_an_acknowledgement_until_something_carries_one() {
        let mut sequence = Sequence::new();
        sequence.encode(&[1, 2]);

        assert!(!sequence.owes_acknowledgement());

        sequence.decode(&[1, 0, 9, 9]).unwrap();
        assert!(sequence.owes_acknowledgement());

        // Anything sent carries the acknowledgement with it.
        sequence.encode(&[]);
        assert!(!sequence.owes_acknowledgement());
    }

    #[test]
    fn refuses_a_length_that_is_neither_an_acknowledgement_nor_a_message() {
        let mut sequence = Sequence::new();

        assert_eq!(sequence.decode(&[1]), Err(TransportError::BadLength(1)));
        assert_eq!(
            sequence.decode(&[1, 2, 3]),
            Err(TransportError::BadLength(3))
        );
    }
}
