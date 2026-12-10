//! Reading what the panel is configured with: which partitions and zones
//! exist, and what they are called.

use super::super::bitmask::BitMask;
use super::super::code::Code;
use super::super::codec::{CodecError, Reader, Writer};
use super::super::varbytes::VarBytes;

/// Partitions and zones are counted from one.
const ASSIGNMENT_OFFSET: usize = 1;

/// The configuration option holding a zone's label.
const ZONE_LABEL: u32 = 1;

/// The configuration option holding a partition's label.
const PARTITION_LABEL: u32 = 3;

/// What a partition's label is numbered by, which is one past the partition.
///
/// Zones are numbered by themselves. The asymmetry is the panel's and is kept
/// as the reference client has it.
const PARTITION_LABEL_SHIFT: u32 = 1;

/// Which partitions the panel has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionAssignment {
    pub partitions: Vec<usize>,
}

impl PartitionAssignment {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let mask = reader.var_bytes()?;

        Ok(Self {
            partitions: BitMask::new(mask.bytes(), ASSIGNMENT_OFFSET).numbers(),
        })
    }
}

/// Which zones belong to a partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneAssignment {
    pub partition: u32,
    pub zones: Vec<usize>,
}

impl ZoneAssignment {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let partition = reader.var_bytes()?.number().unwrap_or(0);
        let mask = reader.rest();

        Ok(Self {
            partition,
            zones: BitMask::new(mask, ASSIGNMENT_OFFSET).numbers(),
        })
    }
}

/// A block of configuration, which is how labels are read.
///
/// One request covers a run of items rather than a single one. The panel
/// hangs up on a client that asks it a question at a time for long enough,
/// and a run is one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// What the first item is numbered, which the answer repeats back.
    first: u32,
    /// The items the panel sent, each as wide as it said.
    items: Vec<Vec<u8>>,
}

impl Configuration {
    /// Asks what a run of zones is called, ends included.
    pub fn zone_labels(from: u32, to: u32) -> Result<Vec<u8>, CodecError> {
        Self::option(ZONE_LABEL, from, to)
    }

    /// Asks what a run of partitions is called, ends included.
    pub fn partition_labels(from: u32, to: u32) -> Result<Vec<u8>, CodecError> {
        Self::option(
            PARTITION_LABEL,
            from + PARTITION_LABEL_SHIFT,
            to + PARTITION_LABEL_SHIFT,
        )
    }

    /// Asks for a run of one option's items.
    fn option(option: u32, from: u32, to: u32) -> Result<Vec<u8>, CodecError> {
        let mut writer = Writer::new();

        writer.u16(Code::Configuration.number());
        writer.var_bytes(&VarBytes::from_number(option))?;
        writer.var_bytes(&VarBytes::from_number(from))?;
        writer.var_bytes(&VarBytes::from_number(to))?;

        Ok(writer.finish())
    }

    /// The labels in the block, by the zone each belongs to.
    pub fn by_zone(&self) -> Vec<(usize, String)> {
        self.numbered(0)
    }

    /// The labels in the block, by the partition each belongs to.
    pub fn by_partition(&self) -> Vec<(usize, String)> {
        self.numbered(PARTITION_LABEL_SHIFT)
    }

    /// The labels against what they are numbered, the panel's own numbering
    /// undone.
    fn numbered(&self, shift: u32) -> Vec<(usize, String)> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(offset, item)| {
                let number = self.first.checked_add(offset as u32)?.checked_sub(shift)?;

                Some((number as usize, String::from(decode_text(item).trim())))
            })
            .collect()
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        // The answer repeats the request, and the range in it says which
        // items follow and how many.
        let _option = reader.var_bytes()?;
        let from = reader.var_bytes()?;

        // Where a run ends is only written when it has a start.
        let to = if from.bytes().is_empty() {
            None
        } else {
            Some(reader.var_bytes()?)
        };

        let length = reader.var_bytes()?.number().unwrap_or(0) as usize;
        let data = reader.rest();

        // Without the first number there is no saying what the items are
        // numbered, and a label against the wrong zone is worse than none.
        let Some(first) = from.number() else {
            return Err(CodecError::BadValue {
                field: "DataOffsetFrom",
                value: 0,
            });
        };

        // A run says how many items it holds. An answer that gives no end,
        // or one before its start, is a block whose items are only as many
        // as the bytes allow.
        let run = match to.and_then(|to| to.number()) {
            Some(last) if last >= first => Some((last - first + 1) as usize),
            _ => None,
        };

        let (width, count) = shape(length, run, data.len())?;

        Ok(Self {
            first,
            items: data
                .chunks_exact(width)
                .take(count)
                .map(<[u8]>::to_vec)
                .collect(),
        })
    }
}

/// How wide one item in a block is, and how many of them there are.
///
/// The panel's length is the whole block when it answers a run of items, and
/// one item when it answers a single one. The two say the same thing on a run
/// of one, and how many bytes followed settles a longer run.
fn shape(
    length: usize,
    run: Option<usize>,
    available: usize,
) -> Result<(usize, usize), CodecError> {
    let refuse = CodecError::BadValue {
        field: "DataLength",
        value: length as u32,
    };

    if length == 0 {
        return Err(refuse);
    }

    let Some(count) = run else {
        // Nothing says where the run ends, so the items are as wide as the
        // panel said and run to the end of the block.
        return if available.is_multiple_of(length) {
            Ok((length, available / length))
        } else {
            Err(refuse)
        };
    };

    if count == 0 {
        return Err(refuse);
    }

    if length.checked_mul(count) == Some(available) {
        return Ok((length, count));
    }

    if length == available && available.is_multiple_of(count) {
        return Ok((length / count, count));
    }

    Err(refuse)
}

/// Reads panel text, which is Windows-1252.
///
/// Every byte maps to a character, so this cannot fail. Only the range 0x80
/// to 0x9F differs from Latin-1, and it is spelled out.
fn decode_text(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{FFFD}',
        '\u{017D}', '\u{FFFD}', '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{FFFD}', '\u{017E}', '\u{0178}',
    ];

    bytes
        .iter()
        .map(|byte| match byte {
            0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
            byte => char::from(*byte),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_which_partitions_exist() {
        let data = [0x02, 0x05, 0x00];
        let mut reader = Reader::new(&data);

        assert_eq!(
            PartitionAssignment::read(&mut reader).unwrap().partitions,
            vec![1, 3]
        );
    }

    #[test]
    fn reads_which_zones_belong_to_a_partition() {
        let data = [0x01, 0x01, 0b0000_0111];
        let mut reader = Reader::new(&data);
        let assignment = ZoneAssignment::read(&mut reader).unwrap();

        assert_eq!(assignment.partition, 1);
        assert_eq!(assignment.zones, vec![1, 2, 3]);
    }

    #[test]
    fn numbers_a_run_of_zones_by_the_zones() {
        let written = Configuration::zone_labels(7, 9).unwrap();

        assert_eq!(&written[0..2], &1905u16.to_be_bytes());
        assert_eq!(&written[2..4], &[1, ZONE_LABEL as u8]);
        assert_eq!(&written[4..6], &[1, 7]);
        assert_eq!(&written[6..8], &[1, 9]);
    }

    #[test]
    fn numbers_a_run_of_partitions_one_past_the_partitions() {
        let written = Configuration::partition_labels(1, 3).unwrap();

        assert_eq!(&written[2..4], &[1, PARTITION_LABEL as u8]);
        assert_eq!(&written[4..6], &[1, 2]);
        assert_eq!(&written[6..8], &[1, 4]);
    }

    #[test]
    fn reads_a_label_and_trims_it() {
        // Option 3, items 2 to 2, eight bytes wide.
        let mut data = vec![0x01, 0x03, 0x01, 0x02, 0x01, 0x02, 0x01, 0x08];
        data.extend_from_slice(b"Maison  ");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(
            configuration.by_partition(),
            vec![(1, String::from("Maison"))]
        );
    }

    #[test]
    fn reads_a_run_of_items_against_their_numbers() {
        // Option 1, items 1 to 3, two bytes wide.
        let mut data = vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x02];
        data.extend_from_slice(b"ab" as &[u8]);
        data.extend_from_slice(b"cd");
        data.extend_from_slice(b"ef");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(
            configuration.by_zone(),
            vec![
                (1, String::from("ab")),
                (2, String::from("cd")),
                (3, String::from("ef")),
            ]
        );
    }

    #[test]
    fn reads_a_run_the_panel_sized_as_one_block() {
        // Option 1, items 1 to 3, and a length that is the three of them
        // together rather than one: what the panel answers a run with.
        let mut data = vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x06];
        data.extend_from_slice(b"abcdef");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(
            configuration.by_zone(),
            vec![
                (1, String::from("ab")),
                (2, String::from("cd")),
                (3, String::from("ef")),
            ]
        );
    }

    #[test]
    fn reads_a_block_whose_end_the_panel_left_out() {
        // Option 1, from item 4, no end: the items are as wide as the panel
        // said and run to the end of the block.
        let mut data = vec![0x01, 0x01, 0x01, 0x04, 0x00, 0x01, 0x02];
        data.extend_from_slice(b"abcd");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(
            configuration.by_zone(),
            vec![(4, String::from("ab")), (5, String::from("cd"))]
        );
    }

    #[test]
    fn refuses_a_block_that_divides_into_neither_shape() {
        // Option 1, items 1 to 3, seven bytes that are neither three items
        // of seven nor three of anything.
        let mut data = vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x07];
        data.extend_from_slice(b"abcdefg");

        let mut reader = Reader::new(&data);

        assert!(matches!(
            Configuration::read(&mut reader),
            Err(CodecError::BadValue { .. })
        ));
    }

    #[test]
    fn reads_a_blank_label_as_no_name_at_all() {
        // Option 1, item 5 to 5, four bytes wide, all spaces: a zone the
        // panel has but nobody named.
        let mut data = vec![0x01, 0x01, 0x01, 0x05, 0x01, 0x05, 0x01, 0x04];
        data.extend_from_slice(b"    ");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(configuration.by_zone(), vec![(5, String::new())]);
    }

    #[test]
    fn reads_the_accented_characters_a_label_may_carry() {
        assert_eq!(decode_text(&[0x53, 0x61, 0x6C, 0x6F, 0x6E]), "Salon");
        assert_eq!(decode_text(&[0xE9]), "é");
        assert_eq!(decode_text(&[0x80]), "€");
    }

    #[test]
    fn refuses_a_block_of_no_width() {
        let data = vec![0x01, 0x03, 0x01, 0x02, 0x01, 0x02, 0x01, 0x00];
        let mut reader = Reader::new(&data);

        assert!(matches!(
            Configuration::read(&mut reader),
            Err(CodecError::BadValue { .. })
        ));
    }
}
