//! The outermost layer: a frame runs between two markers, with any byte that
//! could be mistaken for a marker escaped.

use thiserror::Error;

/// Opens a frame.
const START: u8 = 0x7E;

/// Closes a frame.
const END: u8 = 0x7F;

/// Introduces an escaped byte.
const ESCAPE: u8 = 0x7D;

/// The three bytes that cannot appear as themselves, in the order their
/// escaped forms number them: `ESCAPE` is 0, `START` 1 and `END` 2.
const ESCAPED: [u8; 3] = [ESCAPE, START, END];

/// The panel refuses anything longer.
const MAX_FRAME: usize = 65535;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrameError {
    #[error("a frame started inside another frame")]
    NestedStart,

    #[error("a frame ended before one started")]
    UnopenedEnd,

    #[error("escape marker followed by {0:#04x}, which escapes nothing")]
    BadEscape(u8),

    #[error("a frame reached {MAX_FRAME} bytes without ending")]
    TooLong,
}

/// Wraps one message, escaping the bytes that would otherwise end it.
pub fn frame(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(message.len() + 2);

    out.push(START);

    for &byte in message {
        match ESCAPED.iter().position(|escaped| *escaped == byte) {
            Some(code) => out.extend_from_slice(&[ESCAPE, code as u8]),
            None => out.push(byte),
        }
    }

    out.push(END);

    out
}

/// Reassembles frames from a stream that arrives in arbitrary chunks.
///
/// Bytes before the first start marker are the panel's multi-point
/// communication identifier rather than rubbish, so they are collected and
/// handed over instead of being discarded.
#[derive(Debug, Default)]
pub struct Unframer {
    current: Vec<u8>,
    frames: Vec<Vec<u8>>,
    /// What arrived before any frame did.
    preamble: Vec<u8>,
    inside: bool,
    escaping: bool,
}

impl Unframer {
    /// Feeds raw bytes, holding whatever does not yet complete a frame.
    pub fn push(&mut self, data: &[u8]) -> Result<(), FrameError> {
        for &byte in data {
            self.push_byte(byte)?;
        }

        Ok(())
    }

    /// Takes the oldest complete frame, if any.
    pub fn next_frame(&mut self) -> Option<Vec<u8>> {
        if self.frames.is_empty() {
            return None;
        }

        Some(self.frames.remove(0))
    }

    /// Whatever arrived before the first frame, taken once.
    pub fn take_preamble(&mut self) -> Option<Vec<u8>> {
        if self.preamble.is_empty() {
            return None;
        }

        Some(std::mem::take(&mut self.preamble))
    }

    fn push_byte(&mut self, byte: u8) -> Result<(), FrameError> {
        if self.escaping {
            self.escaping = false;

            let Some(unescaped) = ESCAPED.get(usize::from(byte)) else {
                return Err(FrameError::BadEscape(byte));
            };

            return self.collect(*unescaped);
        }

        match byte {
            START if self.inside => return Err(FrameError::NestedStart),

            START => {
                // Whatever came first identifies the peer rather than
                // belonging to a frame.
                self.preamble.append(&mut self.current);
                self.inside = true;
            }

            END if !self.inside => return Err(FrameError::UnopenedEnd),

            END => {
                self.frames.push(std::mem::take(&mut self.current));
                self.inside = false;
            }

            ESCAPE if self.inside => self.escaping = true,

            byte => self.collect(byte)?,
        }

        Ok(())
    }

    fn collect(&mut self, byte: u8) -> Result<(), FrameError> {
        if self.current.len() == MAX_FRAME {
            self.current.clear();
            self.inside = false;
            self.escaping = false;

            return Err(FrameError::TooLong);
        }

        self.current.push(byte);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unframe(chunks: &[&[u8]]) -> Vec<Vec<u8>> {
        let mut unframer = Unframer::default();
        let mut out = Vec::new();

        for chunk in chunks {
            unframer.push(chunk).unwrap();

            while let Some(frame) = unframer.next_frame() {
                out.push(frame);
            }
        }

        out
    }

    #[test]
    fn wraps_a_message_between_the_markers() {
        assert_eq!(frame(&[0x01, 0x02]), vec![START, 0x01, 0x02, END]);
    }

    #[test]
    fn escapes_each_marker_as_its_own_number() {
        assert_eq!(
            frame(&[ESCAPE, START, END]),
            vec![START, ESCAPE, 0, ESCAPE, 1, ESCAPE, 2, END]
        );
    }

    #[test]
    fn reads_back_what_it_writes() {
        let message = vec![0x00, ESCAPE, 0x42, START, END, 0xFF];
        assert_eq!(unframe(&[&frame(&message)]), vec![message]);
    }

    #[test]
    fn reads_a_frame_split_across_chunks() {
        let framed = frame(&[0x01, END, 0x02]);
        let (head, tail) = framed.split_at(3);

        assert_eq!(unframe(&[head, tail]), vec![vec![0x01, END, 0x02]]);
    }

    #[test]
    fn reads_frames_arriving_back_to_back() {
        let mut stream = frame(&[0x01]);
        stream.extend_from_slice(&frame(&[0x02]));

        assert_eq!(unframe(&[&stream]), vec![vec![0x01], vec![0x02]]);
    }

    #[test]
    fn keeps_what_arrived_before_the_first_frame() {
        let mut unframer = Unframer::default();

        unframer.push(b"ident").unwrap();
        unframer.push(&frame(&[0x01])).unwrap();

        assert_eq!(unframer.take_preamble().unwrap(), b"ident");
        assert_eq!(unframer.next_frame().unwrap(), vec![0x01]);
        assert_eq!(unframer.take_preamble(), None);
    }

    #[test]
    fn refuses_a_frame_opened_inside_another() {
        let mut unframer = Unframer::default();

        assert_eq!(
            unframer.push(&[START, 0x01, START]),
            Err(FrameError::NestedStart)
        );
    }

    #[test]
    fn refuses_an_end_with_no_frame_open() {
        let mut unframer = Unframer::default();

        assert_eq!(unframer.push(&[0x01, END]), Err(FrameError::UnopenedEnd));
    }

    #[test]
    fn refuses_an_escape_of_something_that_is_not_a_marker() {
        let mut unframer = Unframer::default();

        assert_eq!(
            unframer.push(&[START, ESCAPE, 3]),
            Err(FrameError::BadEscape(3))
        );
    }

    #[test]
    fn refuses_a_frame_that_never_ends() {
        let mut unframer = Unframer::default();
        let mut stream = vec![START];
        stream.extend(std::iter::repeat_n(0x01, MAX_FRAME + 1));

        assert_eq!(unframer.push(&stream), Err(FrameError::TooLong));
    }
}
