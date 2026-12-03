//! Reading what the panel is configured with: which partitions and zones
//! exist, and what they are called.

use super::super::bitmask::{BitMask, ByteOrder};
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
            partitions: BitMask::new(mask.bytes(), ASSIGNMENT_OFFSET, ByteOrder::LowestFirst)
                .numbers(),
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
    /// Asks which zones belong to a partition.
    pub fn request(partition: u32) -> Result<Vec<u8>, CodecError> {
        let mut writer = Writer::new();

        writer.u16(Code::ZoneAssignmentConfiguration.number());
        writer.var_bytes(&VarBytes::from_number(partition))?;

        Ok(writer.finish())
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let partition = reader.var_bytes()?.number().unwrap_or(0);
        let mask = reader.rest();

        Ok(Self {
            partition,
            zones: BitMask::new(mask, ASSIGNMENT_OFFSET, ByteOrder::LowestFirst).numbers(),
        })
    }
}

/// A block of configuration, which is how a label is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// The items the panel sent, each as wide as it said.
    pub items: Vec<Vec<u8>>,
}

impl Configuration {
    /// Asks for one zone's label.
    pub fn zone_label(zone: u32) -> Result<Vec<u8>, CodecError> {
        Self::option(ZONE_LABEL, zone)
    }

    /// Asks for one partition's label.
    pub fn partition_label(partition: u32) -> Result<Vec<u8>, CodecError> {
        Self::option(PARTITION_LABEL, partition + PARTITION_LABEL_SHIFT)
    }

    /// Asks for one numbered item of one option.
    fn option(option: u32, number: u32) -> Result<Vec<u8>, CodecError> {
        let mut writer = Writer::new();

        writer.u16(Code::Configuration.number());
        writer.var_bytes(&VarBytes::from_number(option))?;
        writer.var_bytes(&VarBytes::from_number(number))?;
        writer.var_bytes(&VarBytes::from_number(number))?;

        Ok(writer.finish())
    }

    /// The first item read as text, which is what a label request asks for.
    pub fn label(&self) -> Option<String> {
        let text = decode_text(self.items.first()?);

        Some(String::from(text.trim()))
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        // The answer repeats the request, and the range in it says how many
        // items follow.
        let _option = reader.var_bytes()?;
        let from = reader.var_bytes()?;
        let to = reader.var_bytes()?;

        let count = match (from.number(), to.number()) {
            (Some(from), Some(to)) if to >= from => (to - from + 1) as usize,
            _ => 1,
        };

        let width = reader.var_bytes()?.number().unwrap_or(0) as usize;

        if width == 0 {
            return Err(CodecError::BadValue {
                field: "DataLength",
                value: 0,
            });
        }

        let items = (0..count)
            .map(|_| Ok(reader.bytes(width)?.to_vec()))
            .collect::<Result<_, CodecError>>()?;

        Ok(Self { items })
    }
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
    fn numbers_a_zone_label_by_the_zone() {
        let written = Configuration::zone_label(7).unwrap();

        assert_eq!(&written[0..2], &1905u16.to_be_bytes());
        assert_eq!(&written[2..4], &[1, ZONE_LABEL as u8]);
        assert_eq!(&written[4..6], &[1, 7]);
        assert_eq!(&written[6..8], &[1, 7]);
    }

    #[test]
    fn numbers_a_partition_label_one_past_the_partition() {
        let written = Configuration::partition_label(1).unwrap();

        assert_eq!(&written[2..4], &[1, PARTITION_LABEL as u8]);
        assert_eq!(&written[4..6], &[1, 2]);
    }

    #[test]
    fn reads_a_label_and_trims_it() {
        // Option 3, items 2 to 2, eight bytes wide.
        let mut data = vec![0x01, 0x03, 0x01, 0x02, 0x01, 0x02, 0x01, 0x08];
        data.extend_from_slice(b"Maison  ");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(configuration.label().unwrap(), "Maison");
    }

    #[test]
    fn reads_a_run_of_items() {
        let mut data = vec![0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x01, 0x02];
        data.extend_from_slice(b"ab" as &[u8]);
        data.extend_from_slice(b"cd");
        data.extend_from_slice(b"ef");

        let mut reader = Reader::new(&data);
        let configuration = Configuration::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(configuration.items.len(), 3);
        assert_eq!(configuration.label().unwrap(), "ab");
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
