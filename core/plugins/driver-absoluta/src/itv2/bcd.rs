//! Digits packed two to a byte, which the panel uses for versions, its
//! identifier and the access code.
//!
//! Each nibble is a hexadecimal digit, so values above nine are the letters A
//! to F. That is why an access code shorter than the field is padded with
//! `A`: the padding is a nibble the panel reads as "not a digit".

/// Packs a run of hexadecimal digits, two per byte.
///
/// Returns nothing for an odd number of digits or anything that is not a
/// hexadecimal digit.
pub fn encode(digits: &str) -> Option<Vec<u8>> {
    if !digits.len().is_multiple_of(2) {
        return None;
    }

    digits
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = nibble(pair[0])?;
            let low = nibble(pair[1])?;

            Some(high << 4 | low)
        })
        .collect()
}

/// Unpacks bytes into the digits they hold.
pub fn decode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        out.push(digit(byte >> 4));
        out.push(digit(byte & 0x0F));
    }

    out
}

fn nibble(character: u8) -> Option<u8> {
    match character {
        b'0'..=b'9' => Some(character - b'0'),
        b'A'..=b'F' => Some(character - b'A' + 10),
        b'a'..=b'f' => Some(character - b'a' + 10),
        _ => None,
    }
}

fn digit(nibble: u8) -> char {
    char::from(if nibble < 10 {
        b'0' + nibble
    } else {
        b'A' + nibble - 10
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_two_digits_to_a_byte() {
        assert_eq!(encode("0100").unwrap(), vec![0x01, 0x00]);
        assert_eq!(encode("0203").unwrap(), vec![0x02, 0x03]);
        assert_eq!(encode("00000000").unwrap(), vec![0, 0, 0, 0]);
    }

    #[test]
    fn packs_the_letters_a_padded_access_code_uses() {
        assert_eq!(encode("AA1234").unwrap(), vec![0xAA, 0x12, 0x34]);
    }

    #[test]
    fn reads_back_what_it_packs() {
        for digits in ["0100", "AA1234", "3500001E02030000010301"] {
            assert_eq!(decode(&encode(digits).unwrap()), digits);
        }
    }

    #[test]
    fn refuses_an_odd_number_of_digits() {
        assert_eq!(encode("123"), None);
    }

    #[test]
    fn refuses_something_that_is_not_a_digit() {
        assert_eq!(encode("12G4"), None);
    }
}
