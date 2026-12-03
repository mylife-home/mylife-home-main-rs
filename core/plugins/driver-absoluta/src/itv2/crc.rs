//! CRC-16/CCITT-FALSE, which the data layer appends to every message.

/// The generator the panel uses, 0x1021 with no reflection.
const POLYNOMIAL: u16 = 0x1021;

/// All ones to start, and nothing xored at the end.
const INITIAL: u16 = 0xFFFF;

/// One table entry per leading byte.
const TABLE: [u16; 256] = build_table();

const fn build_table() -> [u16; 256] {
    let mut table = [0; 256];
    let mut index = 0;

    while index < 256 {
        let mut value = (index as u16) << 8;
        let mut bit = 0;

        while bit < 8 {
            value = if value & 0x8000 != 0 {
                (value << 1) ^ POLYNOMIAL
            } else {
                value << 1
            };

            bit += 1;
        }

        table[index] = value;
        index += 1;
    }

    table
}

/// The checksum of a run of bytes.
pub fn checksum(bytes: &[u8]) -> u16 {
    bytes.iter().fold(INITIAL, |crc, byte| {
        TABLE[usize::from((crc >> 8) as u8 ^ byte)] ^ (crc << 8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The check value every CRC-16/CCITT-FALSE implementation publishes, so
    /// this pins the variant rather than agreeing with whatever was written.
    #[test]
    fn matches_the_published_check_value() {
        assert_eq!(checksum(b"123456789"), 0x29B1);
    }

    #[test]
    fn starts_from_all_ones() {
        assert_eq!(checksum(&[]), INITIAL);
    }

    #[test]
    fn notices_a_byte_that_changed() {
        assert_ne!(checksum(&[1, 2, 3]), checksum(&[1, 2, 4]));
    }

    #[test]
    fn notices_bytes_that_swapped_places() {
        assert_ne!(checksum(&[1, 2]), checksum(&[2, 1]));
    }
}
