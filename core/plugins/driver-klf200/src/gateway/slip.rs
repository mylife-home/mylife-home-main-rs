use thiserror::Error;

/// SLIP markers, table 4.
const END: u8 = 0xC0;
const ESC: u8 = 0xDB;
const ESC_END: u8 = 0xDC;
const ESC_ESC: u8 = 0xDD;

/// The largest transport frame is 250 bytes of data plus five of overhead, so
/// anything longer is a desynchronised stream rather than a frame.
const MAX_FRAME: usize = 255;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SlipError {
    #[error("escape marker followed by {0:#04x}, expected ESC_END or ESC_ESC")]
    BadEscape(u8),

    #[error("frame exceeds {MAX_FRAME} bytes without an end marker")]
    Oversized,
}

/// Packs one transport frame between end markers, escaping the markers that
/// appear in it, section 4.5.
pub fn encode(frame: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(frame.len() + 2);

    out.push(END);

    for &byte in frame {
        match byte {
            END => out.extend_from_slice(&[ESC, ESC_END]),
            ESC => out.extend_from_slice(&[ESC, ESC_ESC]),
            byte => out.push(byte),
        }
    }

    out.push(END);

    out
}

/// Reassembles frames from a byte stream that arrives in arbitrary chunks.
///
/// An end marker both closes a frame and opens the next, so senders that pack
/// frames as `END data END` and senders that share one marker between two
/// frames are both read correctly. Bytes before the first marker accumulate
/// into a frame whose checksum then rejects it, which lets the stream
/// resynchronise rather than stall.
#[derive(Debug, Default)]
pub struct Decoder {
    current: Vec<u8>,
    frames: Vec<Vec<u8>>,
    escaping: bool,
}

impl Decoder {
    /// Feeds raw bytes, holding whatever does not yet complete a frame.
    pub fn push(&mut self, data: &[u8]) -> Result<(), SlipError> {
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

    fn push_byte(&mut self, byte: u8) -> Result<(), SlipError> {
        if self.escaping {
            self.escaping = false;

            let unescaped = match byte {
                ESC_END => END,
                ESC_ESC => ESC,
                byte => return Err(SlipError::BadEscape(byte)),
            };

            return self.collect(unescaped);
        }

        match byte {
            END => {
                // Repeated markers, and the marker opening the first frame,
                // carry no data to emit.
                if !self.current.is_empty() {
                    self.frames.push(std::mem::take(&mut self.current));
                }
            }
            ESC => self.escaping = true,
            byte => self.collect(byte)?,
        }

        Ok(())
    }

    fn collect(&mut self, byte: u8) -> Result<(), SlipError> {
        if self.current.len() == MAX_FRAME {
            self.current.clear();
            self.escaping = false;
            return Err(SlipError::Oversized);
        }

        self.current.push(byte);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(chunks: &[&[u8]]) -> Vec<Vec<u8>> {
        let mut decoder = Decoder::default();
        let mut out = Vec::new();

        for chunk in chunks {
            decoder.push(chunk).unwrap();

            while let Some(frame) = decoder.next_frame() {
                out.push(frame);
            }
        }

        out
    }

    #[test]
    fn wraps_a_frame_in_end_markers() {
        assert_eq!(encode(&[0x01, 0x02]), vec![END, 0x01, 0x02, END]);
    }

    #[test]
    fn escapes_both_markers() {
        assert_eq!(
            encode(&[END, 0x01, ESC]),
            vec![END, ESC, ESC_END, 0x01, ESC, ESC_ESC, END]
        );
    }

    #[test]
    fn reads_back_what_it_writes() {
        let frame = vec![0x00, 0x04, END, ESC, 0x35];
        assert_eq!(decode(&[&encode(&frame)]), vec![frame]);
    }

    #[test]
    fn reads_frames_split_across_chunks() {
        let encoded = encode(&[0x01, END, 0x02]);
        let (head, tail) = encoded.split_at(3);

        assert_eq!(decode(&[head, tail]), vec![vec![0x01, END, 0x02]]);
    }

    #[test]
    fn reads_frames_packed_back_to_back() {
        let mut stream = encode(&[0x01]);
        stream.extend_from_slice(&encode(&[0x02]));

        assert_eq!(decode(&[&stream]), vec![vec![0x01], vec![0x02]]);
    }

    #[test]
    fn reads_frames_sharing_one_marker() {
        let stream = [END, 0x01, END, 0x02, END];
        assert_eq!(decode(&[&stream]), vec![vec![0x01], vec![0x02]]);
    }

    #[test]
    fn holds_an_incomplete_frame() {
        let mut decoder = Decoder::default();
        decoder.push(&[END, 0x01]).unwrap();

        assert_eq!(decoder.next_frame(), None);
    }

    #[test]
    fn rejects_an_unknown_escape() {
        let mut decoder = Decoder::default();

        assert_eq!(
            decoder.push(&[END, ESC, 0x42]),
            Err(SlipError::BadEscape(0x42))
        );
    }

    #[test]
    fn rejects_a_stream_with_no_end_marker() {
        let mut decoder = Decoder::default();

        assert_eq!(
            decoder.push(&vec![0x01; MAX_FRAME + 1]),
            Err(SlipError::Oversized)
        );
    }
}
