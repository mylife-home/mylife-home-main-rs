//! Reading and writing the fields of a command, in the order they appear.
//!
//! Field widths and counts routinely depend on fields that came before, so a
//! message reads itself rather than declaring a shape: whatever it has
//! already read is simply in scope for the next line.

use thiserror::Error;

use super::varbytes::{MAX_LENGTH, VarBytes};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CodecError {
    #[error("ran out {position} bytes in, wanting {needed} with {available} left")]
    Truncated {
        position: usize,
        needed: usize,
        available: usize,
    },

    #[error("{remaining} bytes left over after a {layout} byte layout")]
    Trailing { layout: usize, remaining: usize },

    #[error("a field of {0} bytes does not fit a one byte length")]
    TooLong(usize),

    #[error("{field} holds {value:#x}, which this does not understand")]
    BadValue { field: &'static str, value: u32 },
}

/// Reads fields in order, bounds checked.
pub struct Reader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    /// How far in reading has got.
    pub fn position(&self) -> usize {
        self.position
    }

    pub fn u8(&mut self) -> Result<u8, CodecError> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, CodecError> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    pub fn array<const COUNT: usize>(&mut self) -> Result<[u8; COUNT], CodecError> {
        let mut out = [0; COUNT];
        out.copy_from_slice(self.take(COUNT)?);

        Ok(out)
    }

    pub fn bytes(&mut self, count: usize) -> Result<&'a [u8], CodecError> {
        self.take(count)
    }

    /// A field that carries its own length.
    pub fn var_bytes(&mut self) -> Result<VarBytes, CodecError> {
        let length = usize::from(self.u8()?);

        Ok(VarBytes::new(self.take(length)?.to_vec()))
    }

    /// Everything not yet read, which several commands end with.
    pub fn rest(&mut self) -> &'a [u8] {
        let rest = &self.data[self.position..];
        self.position = self.data.len();

        rest
    }

    pub fn is_empty(&self) -> bool {
        self.position == self.data.len()
    }

    /// Checks the layout accounted for every byte.
    pub fn finish(&self) -> Result<(), CodecError> {
        let remaining = self.data.len() - self.position;

        if remaining > 0 {
            return Err(CodecError::Trailing {
                layout: self.position,
                remaining,
            });
        }

        Ok(())
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], CodecError> {
        let end = self.position + count;

        if end > self.data.len() {
            return Err(CodecError::Truncated {
                position: self.position,
                needed: count,
                available: self.data.len() - self.position,
            });
        }

        let taken = &self.data[self.position..end];
        self.position = end;

        Ok(taken)
    }
}

/// Writes fields in order.
#[derive(Debug, Default)]
pub struct Writer(Vec<u8>);

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn u8(&mut self, value: u8) -> &mut Self {
        self.0.push(value);
        self
    }

    pub fn u16(&mut self, value: u16) -> &mut Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub fn bytes(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.extend_from_slice(bytes);
        self
    }

    /// A field preceded by its own length.
    pub fn var_bytes(&mut self, value: &VarBytes) -> Result<&mut Self, CodecError> {
        if value.len() > MAX_LENGTH {
            return Err(CodecError::TooLong(value.len()));
        }

        self.0.push(value.len() as u8);
        self.0.extend_from_slice(value.bytes());

        Ok(self)
    }

    pub fn finish(self) -> Vec<u8> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_in_order_and_width() {
        let data = [0x01, 0x02, 0x03, 0x02, 0xAA, 0xBB];
        let mut reader = Reader::new(&data);

        assert_eq!(reader.u8().unwrap(), 0x01);
        assert_eq!(reader.u16().unwrap(), 0x0203);
        assert_eq!(reader.var_bytes().unwrap().bytes(), &[0xAA, 0xBB]);
        assert!(reader.finish().is_ok());
    }

    #[test]
    fn stops_at_the_end_of_the_data() {
        let mut reader = Reader::new(&[0x01]);

        assert_eq!(
            reader.u16(),
            Err(CodecError::Truncated {
                position: 0,
                needed: 2,
                available: 1
            })
        );
    }

    #[test]
    fn a_length_longer_than_what_follows_is_refused() {
        let mut reader = Reader::new(&[0x04, 0xAA]);

        assert!(matches!(
            reader.var_bytes(),
            Err(CodecError::Truncated { .. })
        ));
    }

    #[test]
    fn reports_a_layout_that_left_bytes_behind() {
        let data = [0x01, 0x02];
        let mut reader = Reader::new(&data);

        reader.u8().unwrap();

        assert_eq!(
            reader.finish(),
            Err(CodecError::Trailing {
                layout: 1,
                remaining: 1
            })
        );
    }

    #[test]
    fn takes_everything_that_is_left() {
        let data = [0x01, 0x02, 0x03];
        let mut reader = Reader::new(&data);

        reader.u8().unwrap();

        assert_eq!(reader.rest(), &[0x02, 0x03]);
        assert!(reader.is_empty());
        assert!(reader.finish().is_ok());
    }

    #[test]
    fn writes_fields_in_order() {
        let mut writer = Writer::new();

        writer.u8(0x01).u16(0x0203);
        writer.var_bytes(&VarBytes::new(vec![0xAA])).unwrap();

        assert_eq!(writer.finish(), vec![0x01, 0x02, 0x03, 0x01, 0xAA]);
    }

    #[test]
    fn refuses_a_field_too_long_for_its_length_byte() {
        let mut writer = Writer::new();

        assert_eq!(
            writer.var_bytes(&VarBytes::new(vec![0; 256])).err(),
            Some(CodecError::TooLong(256))
        );
    }

    #[test]
    fn reads_back_what_it_writes() {
        let value = VarBytes::new(vec![1, 2, 3]);

        let mut writer = Writer::new();
        writer.var_bytes(&value).unwrap();
        let written = writer.finish();

        let mut reader = Reader::new(&written);
        assert_eq!(reader.var_bytes().unwrap(), value);
        assert!(reader.finish().is_ok());
    }
}
