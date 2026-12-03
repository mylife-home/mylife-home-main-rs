//! A length-prefixed run of bytes, which the protocol uses wherever a number
//! has no fixed width.

use std::fmt;

/// The length is written in one byte.
pub const MAX_LENGTH: usize = 255;

/// Bytes preceded by their own count, read big-endian when taken as a number.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct VarBytes(Vec<u8>);

impl VarBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The shortest encoding of a number, with no leading zero.
    pub fn from_number(value: u32) -> Self {
        let bytes = value.to_be_bytes();
        let first = bytes.iter().position(|byte| *byte != 0).unwrap_or(4);

        Self(bytes[first..].to_vec())
    }

    /// A number in a fixed width, zero padded on the left.
    pub fn from_number_padded(value: u32, width: usize) -> Self {
        let mut bytes = vec![0; width];
        let short = Self::from_number(value).0;

        let start = width.saturating_sub(short.len());
        bytes[start..].copy_from_slice(&short[short.len() - (width - start)..]);

        Self(bytes)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Read as a big-endian unsigned number, or nothing if it is too wide to
    /// hold.
    pub fn number(&self) -> Option<u32> {
        let significant: &[u8] = match self.0.iter().position(|byte| *byte != 0) {
            Some(first) => &self.0[first..],
            None => return Some(0),
        };

        if significant.len() > 4 {
            return None;
        }

        Some(
            significant
                .iter()
                .fold(0, |value, byte| value << 8 | u32::from(*byte)),
        )
    }

    /// Whether two of these mean the same number.
    ///
    /// Widths vary between a request and the answer that echoes it, so
    /// leading zeros are not part of the value. This is how an answer is
    /// matched to what asked for it.
    pub fn equivalent(&self, other: &Self) -> bool {
        let shared = self.0.len().min(other.0.len());

        let tails_match = self.0[self.0.len() - shared..] == other.0[other.0.len() - shared..];
        let self_padding = self.0[..self.0.len() - shared].iter().all(|b| *b == 0);
        let other_padding = other.0[..other.0.len() - shared].iter().all(|b| *b == 0);

        tails_match && self_padding && other_padding
    }
}

impl fmt::Debug for VarBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VarBytes(")?;

        for byte in &self.0 {
            write!(f, "{byte:02X}")?;
        }

        write!(f, ")")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_number_without_leading_zeros() {
        assert_eq!(VarBytes::from_number(0).bytes(), &[] as &[u8]);
        assert_eq!(VarBytes::from_number(7).bytes(), &[7]);
        assert_eq!(VarBytes::from_number(0x0100).bytes(), &[0x01, 0x00]);
        assert_eq!(
            VarBytes::from_number(0x01020304).bytes(),
            &[0x01, 0x02, 0x03, 0x04]
        );
    }

    #[test]
    fn pads_a_number_to_a_width() {
        assert_eq!(VarBytes::from_number_padded(7, 1).bytes(), &[7]);
        assert_eq!(VarBytes::from_number_padded(7, 3).bytes(), &[0, 0, 7]);
        assert_eq!(
            VarBytes::from_number_padded(0x0100, 4).bytes(),
            &[0, 0, 0x01, 0x00]
        );
    }

    #[test]
    fn reads_back_a_number() {
        for value in [0u32, 1, 255, 256, 65535, 0x01020304] {
            assert_eq!(VarBytes::from_number(value).number(), Some(value));
        }
    }

    #[test]
    fn reads_a_number_through_its_padding() {
        assert_eq!(VarBytes::new(vec![0, 0, 7]).number(), Some(7));
        assert_eq!(VarBytes::new(vec![]).number(), Some(0));
    }

    #[test]
    fn has_no_number_when_it_is_too_wide() {
        assert_eq!(VarBytes::new(vec![1, 2, 3, 4, 5]).number(), None);
        // Padding does not count towards the width.
        assert_eq!(
            VarBytes::new(vec![0, 1, 2, 3, 4]).number(),
            Some(0x01020304)
        );
    }

    #[test]
    fn two_widths_of_the_same_number_are_equivalent() {
        assert!(VarBytes::new(vec![7]).equivalent(&VarBytes::new(vec![0, 7])));
        assert!(VarBytes::new(vec![0, 0, 7]).equivalent(&VarBytes::new(vec![7])));
        assert!(VarBytes::new(vec![]).equivalent(&VarBytes::new(vec![0, 0])));
    }

    #[test]
    fn different_numbers_are_not_equivalent() {
        assert!(!VarBytes::new(vec![7]).equivalent(&VarBytes::new(vec![8])));
        assert!(!VarBytes::new(vec![1, 0]).equivalent(&VarBytes::new(vec![1])));
    }
}
