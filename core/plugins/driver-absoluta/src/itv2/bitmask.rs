//! A run of bytes read as numbered flags, which is how the panel reports
//! which partitions and zones exist and what state each is in.

/// Which end of the run holds the lowest numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    /// The first byte, which is what nearly every mask uses.
    LowestFirst,

    /// The last byte.
    LowestLast,
}

/// Flags over a run of bytes.
///
/// Bits run from the least significant upwards within each byte. The offset
/// is the number the first bit carries, so a mask of things counted from one
/// has an offset of one and nothing is numbered zero.
#[derive(Debug, Clone, Copy)]
pub struct BitMask<'a> {
    bytes: &'a [u8],
    offset: usize,
    order: ByteOrder,
}

impl<'a> BitMask<'a> {
    pub fn new(bytes: &'a [u8], offset: usize, order: ByteOrder) -> Self {
        Self {
            bytes,
            offset,
            order,
        }
    }

    /// Whether that number is set, or nothing if the mask does not carry it.
    pub fn get(&self, number: usize) -> Option<bool> {
        let index = number.checked_sub(self.offset)?;
        let byte = self.byte_of(index)?;

        Some(self.bytes[byte] >> (index % 8) & 1 != 0)
    }

    /// Every number this mask has set, in order.
    pub fn numbers(&self) -> Vec<usize> {
        (self.offset..self.offset + self.bytes.len() * 8)
            .filter(|number| self.get(*number) == Some(true))
            .collect()
    }

    /// The bytes of a mask carrying these numbers.
    ///
    /// A number below the offset cannot be carried and is left out.
    pub fn encode(numbers: &[usize], offset: usize, order: ByteOrder) -> Vec<u8> {
        let indexes: Vec<usize> = numbers
            .iter()
            .filter_map(|number| number.checked_sub(offset))
            .collect();

        let Some(highest) = indexes.iter().max() else {
            return Vec::new();
        };

        let length = highest / 8 + 1;
        let mut bytes = vec![0; length];

        for index in indexes {
            let byte = match order {
                ByteOrder::LowestFirst => index / 8,
                ByteOrder::LowestLast => length - index / 8 - 1,
            };

            bytes[byte] |= 1 << (index % 8);
        }

        bytes
    }

    fn byte_of(&self, index: usize) -> Option<usize> {
        let position = index / 8;

        if position >= self.bytes.len() {
            return None;
        }

        Some(match self.order {
            ByteOrder::LowestFirst => position,
            ByteOrder::LowestLast => self.bytes.len() - position - 1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bits_from_the_bottom_of_each_byte() {
        let bytes = [0b0000_0101];
        let mask = BitMask::new(&bytes, 0, ByteOrder::LowestFirst);

        assert_eq!(mask.get(0), Some(true));
        assert_eq!(mask.get(1), Some(false));
        assert_eq!(mask.get(2), Some(true));
        assert_eq!(mask.numbers(), vec![0, 2]);
    }

    #[test]
    fn counts_on_from_the_offset() {
        let bytes = [0b0000_0001];
        let mask = BitMask::new(&bytes, 1, ByteOrder::LowestFirst);

        // Nothing is numbered below the offset.
        assert_eq!(mask.get(0), None);
        assert_eq!(mask.get(1), Some(true));
        assert_eq!(mask.numbers(), vec![1]);
    }

    #[test]
    fn carries_on_into_later_bytes() {
        let bytes = [0x00, 0b0000_0010];
        let mask = BitMask::new(&bytes, 0, ByteOrder::LowestFirst);

        assert_eq!(mask.numbers(), vec![9]);
    }

    #[test]
    fn reads_the_other_byte_order_from_the_far_end() {
        let bytes = [0b0000_0010, 0x00];

        let first = BitMask::new(&bytes, 0, ByteOrder::LowestFirst);
        let last = BitMask::new(&bytes, 0, ByteOrder::LowestLast);

        assert_eq!(first.numbers(), vec![1]);
        assert_eq!(last.numbers(), vec![9]);
    }

    #[test]
    fn has_nothing_to_say_about_a_number_past_its_end() {
        let bytes = [0xFF];
        let mask = BitMask::new(&bytes, 0, ByteOrder::LowestFirst);

        assert_eq!(mask.get(8), None);
    }

    #[test]
    fn writes_a_mask_that_reads_back() {
        for numbers in [vec![1], vec![1, 3], vec![1, 9, 17], vec![2, 4, 6, 8]] {
            let bytes = BitMask::encode(&numbers, 1, ByteOrder::LowestFirst);
            let mask = BitMask::new(&bytes, 1, ByteOrder::LowestFirst);

            assert_eq!(mask.numbers(), numbers);
        }
    }

    #[test]
    fn writes_nothing_for_nothing() {
        assert!(BitMask::encode(&[], 1, ByteOrder::LowestFirst).is_empty());
    }

    #[test]
    fn writes_only_as_many_bytes_as_it_needs() {
        assert_eq!(BitMask::encode(&[1], 1, ByteOrder::LowestFirst).len(), 1);
        assert_eq!(BitMask::encode(&[8], 1, ByteOrder::LowestFirst).len(), 1);
        assert_eq!(BitMask::encode(&[9], 1, ByteOrder::LowestFirst).len(), 2);
    }

    /// The partitions mask of a real exchange, which reports one partition.
    #[test]
    fn reads_the_partitions_of_a_recorded_exchange() {
        let bytes = [0x01, 0x00];
        let mask = BitMask::new(&bytes, 1, ByteOrder::LowestFirst);

        assert_eq!(mask.numbers(), vec![1]);
    }

    /// The status word from the same exchange, three bytes wide and counted
    /// from zero.
    #[test]
    fn reads_the_status_word_of_a_recorded_exchange() {
        let bytes = [0x05, 0x00, 0x00];
        let mask = BitMask::new(&bytes, 0, ByteOrder::LowestFirst);

        assert_eq!(mask.numbers(), vec![0, 2]);
    }
}
