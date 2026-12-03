//! Asking the panel what state its partitions and zones are in.

use super::super::bitmask::{BitMask, ByteOrder};
use super::super::code::Code;
use super::super::codec::{CodecError, Reader, Writer};
use super::super::varbytes::VarBytes;

/// Partitions are counted from one.
const PARTITION_OFFSET: usize = 1;

/// Bits within a status word are counted from zero.
const STATUS_OFFSET: usize = 0;

/// What a partition's status word reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionFlag {
    Armed,
    Stay,
    Away,
    Night,
    NoDelay,
    Alarm,
    Troubles,
    AlarmInMemory,
    Fire,
}

impl PartitionFlag {
    /// The bit this flag occupies.
    pub fn bit(self) -> usize {
        match self {
            Self::Armed => 0,
            Self::Stay => 1,
            Self::Away => 2,
            Self::Night => 3,
            Self::NoDelay => 4,
            Self::Alarm => 8,
            Self::Troubles => 9,
            Self::AlarmInMemory => 12,
            Self::Fire => 17,
        }
    }

    /// The name a component configures this flag by.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "armed" => Self::Armed,
            "stay" => Self::Stay,
            "away" => Self::Away,
            "night" => Self::Night,
            "no-delay" => Self::NoDelay,
            "alarm" => Self::Alarm,
            "troubles" => Self::Troubles,
            "alarm-in-memory" => Self::AlarmInMemory,
            "fire" => Self::Fire,
            _ => return None,
        })
    }
}

/// What a zone's status word reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneFlag {
    Open,
    Tamper,
    Fault,
    LowBattery,
    Delinquency,
    Alarm,
    AlarmInMemory,
    ByPassed,
}

impl ZoneFlag {
    pub fn bit(self) -> usize {
        match self {
            Self::Open => 0,
            Self::Tamper => 1,
            Self::Fault => 2,
            Self::LowBattery => 3,
            Self::Delinquency => 4,
            Self::Alarm => 5,
            Self::AlarmInMemory => 6,
            Self::ByPassed => 7,
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "open" => Self::Open,
            "tamper" => Self::Tamper,
            "fault" => Self::Fault,
            "lowBattery" => Self::LowBattery,
            "delinquency" => Self::Delinquency,
            "alarm" => Self::Alarm,
            "alarm-in-memory" => Self::AlarmInMemory,
            "by-passed" => Self::ByPassed,
            _ => return None,
        })
    }
}

/// One thing's flags, as wide as the panel chose to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusWord(Vec<u8>);

impl StatusWord {
    /// Whether that bit is set. A bit the word is too narrow to carry is not
    /// set.
    pub fn bit(&self, bit: usize) -> bool {
        BitMask::new(&self.0, STATUS_OFFSET, ByteOrder::LowestFirst)
            .get(bit)
            .unwrap_or(false)
    }

    pub fn partition(&self, flag: PartitionFlag) -> bool {
        self.bit(flag.bit())
    }

    pub fn zone(&self, flag: ZoneFlag) -> bool {
        self.bit(flag.bit())
    }
}

/// The state of the partitions that were asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionStatus {
    /// Which partitions this reports on, in the order the words follow.
    pub partitions: Vec<usize>,
    pub statuses: Vec<StatusWord>,
}

impl PartitionStatus {
    /// Each partition with its own word.
    ///
    /// The words arrive in the order of the partitions asked about, not
    /// numbered, so pairing them here is what keeps a partition from being
    /// read against another's status.
    pub fn by_partition(&self) -> Vec<(usize, &StatusWord)> {
        self.partitions
            .iter()
            .copied()
            .zip(&self.statuses)
            .collect()
    }

    /// Asks about a set of partitions.
    pub fn request(partitions: &[usize]) -> Result<Vec<u8>, CodecError> {
        let mask = BitMask::encode(partitions, PARTITION_OFFSET, ByteOrder::LowestFirst);

        let mut writer = Writer::new();
        writer.u16(Code::PartitionStatus.number());
        writer.var_bytes(&VarBytes::new(mask))?;

        Ok(writer.finish())
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        // The answer repeats the request, and the mask in it says how many
        // words follow and which partition each belongs to.
        let asked = reader.var_bytes()?;
        let partitions =
            BitMask::new(asked.bytes(), PARTITION_OFFSET, ByteOrder::LowestFirst).numbers();

        let width = usize::from(reader.u8()?);
        let statuses = read_words(reader, width, partitions.len())?;

        Ok(Self {
            partitions,
            statuses,
        })
    }
}

/// The state of a run of zones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneStatus {
    /// The first zone the run covers.
    pub first: usize,
    pub statuses: Vec<StatusWord>,
}

impl ZoneStatus {
    /// Each zone with its own word.
    pub fn by_zone(&self) -> Vec<(usize, &StatusWord)> {
        (self.first..).zip(&self.statuses).collect()
    }

    /// Asks about a run of zones starting at one.
    pub fn request(first: usize, count: usize) -> Result<Vec<u8>, CodecError> {
        let mut writer = Writer::new();

        writer.u16(Code::ZoneStatus.number());
        writer.var_bytes(&VarBytes::from_number(first as u32))?;
        writer.var_bytes(&VarBytes::from_number(count as u32))?;

        Ok(writer.finish())
    }

    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let first = reader.var_bytes()?;
        let count = reader.var_bytes()?;

        let first = first.number().unwrap_or(0) as usize;
        let count = count.number().unwrap_or(0) as usize;

        let width = usize::from(reader.u8()?);
        let statuses = read_words(reader, width, count)?;

        Ok(Self { first, statuses })
    }
}

/// How much the panel has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemCapabilities {
    pub zones: u32,
    pub users: u32,
    pub partitions: u32,
    pub key_fobs: u32,
    pub prox_tags: u32,
    pub outputs: u32,
}

impl SystemCapabilities {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let number = |field: &'static str, reader: &mut Reader<'_>| {
            reader.var_bytes().and_then(|value| {
                value
                    .number()
                    .ok_or(CodecError::BadValue { field, value: 0 })
            })
        };

        Ok(Self {
            zones: number("MaxZones", reader)?,
            users: number("MaxUsers", reader)?,
            partitions: number("MaxPartitions", reader)?,
            key_fobs: number("MaxFOBs", reader)?,
            prox_tags: number("MaxProxTags", reader)?,
            outputs: number("MaxOutputs", reader)?,
        })
    }
}

/// Reads a run of equally wide status words.
fn read_words(
    reader: &mut Reader<'_>,
    width: usize,
    count: usize,
) -> Result<Vec<StatusWord>, CodecError> {
    if width == 0 {
        return Err(CodecError::BadValue {
            field: "status width",
            value: 0,
        });
    }

    (0..count)
        .map(|_| Ok(StatusWord(reader.bytes(width)?.to_vec())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exchange recorded while the panel was disarmed: one partition,
    /// three bytes of status.
    fn disarmed() -> Vec<u8> {
        vec![0x02, 0x01, 0x00, 0x03, 0x02, 0x00, 0x00]
    }

    #[test]
    fn reads_the_recorded_disarmed_exchange() {
        let data = disarmed();
        let mut reader = Reader::new(&data);
        let status = PartitionStatus::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(status.partitions, vec![1]);
        assert_eq!(status.statuses.len(), 1);

        let [(partition, word)] = status.by_partition()[..] else {
            panic!("expected one partition");
        };

        assert_eq!(partition, 1);
        assert!(!word.partition(PartitionFlag::Armed));
        assert!(word.partition(PartitionFlag::Stay));
    }

    /// The same exchange after arming, which sets two different bits.
    #[test]
    fn reads_the_recorded_armed_exchange() {
        let data = vec![0x02, 0x01, 0x00, 0x03, 0x05, 0x00, 0x00];
        let mut reader = Reader::new(&data);
        let status = PartitionStatus::read(&mut reader).unwrap();

        let word = &status.statuses[0];

        assert!(word.partition(PartitionFlag::Armed));
        assert!(word.partition(PartitionFlag::Away));
        assert!(!word.partition(PartitionFlag::Stay));
    }

    #[test]
    fn pairs_each_partition_with_its_own_word() {
        // Partitions one and three, so the second word belongs to three.
        let data = vec![0x01, 0x05, 0x01, 0x01, 0x02];
        let mut reader = Reader::new(&data);
        let status = PartitionStatus::read(&mut reader).unwrap();

        assert_eq!(status.partitions, vec![1, 3]);
        assert_eq!(
            status
                .by_partition()
                .iter()
                .map(|(partition, _)| *partition)
                .collect::<Vec<_>>(),
            vec![1, 3]
        );
        assert!(status.by_partition()[1].1.partition(PartitionFlag::Stay));
    }

    #[test]
    fn asks_about_the_partitions_it_was_given() {
        let written = PartitionStatus::request(&[1]).unwrap();

        assert_eq!(&written[0..2], &2066u16.to_be_bytes());
        assert_eq!(written[2], 1);
        assert_eq!(written[3], 0x01);
    }

    #[test]
    fn reads_a_run_of_zones() {
        // Zones one to three, one byte of status each.
        let data = vec![0x01, 0x01, 0x01, 0x03, 0x01, 0x01, 0x00, 0x02];
        let mut reader = Reader::new(&data);
        let status = ZoneStatus::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(status.first, 1);
        assert_eq!(status.statuses.len(), 3);

        let pairs = status.by_zone();
        assert_eq!(pairs[0].0, 1);
        assert!(pairs[0].1.zone(ZoneFlag::Open));
        assert!(!pairs[1].1.zone(ZoneFlag::Open));
        assert!(pairs[2].1.zone(ZoneFlag::Tamper));
    }

    #[test]
    fn asks_about_a_run_of_zones() {
        let written = ZoneStatus::request(1, 32).unwrap();

        assert_eq!(&written[0..2], &2065u16.to_be_bytes());
        assert_eq!(&written[2..4], &[1, 1]);
        assert_eq!(&written[4..6], &[1, 32]);
    }

    #[test]
    fn a_narrow_word_reports_the_bits_it_does_not_carry_as_clear() {
        let word = StatusWord(vec![0xFF]);

        assert!(word.partition(PartitionFlag::Armed));
        // Fire is bit 17, which one byte does not reach.
        assert!(!word.partition(PartitionFlag::Fire));
    }

    #[test]
    fn refuses_a_status_of_no_width() {
        let data = vec![0x01, 0x01, 0x00];
        let mut reader = Reader::new(&data);

        assert!(matches!(
            PartitionStatus::read(&mut reader),
            Err(CodecError::BadValue { .. })
        ));
    }

    #[test]
    fn reads_the_capabilities() {
        let data = vec![1, 64, 1, 32, 1, 2, 1, 0, 1, 0, 1, 8];
        let mut reader = Reader::new(&data);
        let capabilities = SystemCapabilities::read(&mut reader).unwrap();

        assert_eq!(capabilities.zones, 64);
        assert_eq!(capabilities.users, 32);
        assert_eq!(capabilities.partitions, 2);
        assert_eq!(capabilities.outputs, 8);
    }

    #[test]
    fn knows_the_names_a_component_configures() {
        assert_eq!(PartitionFlag::parse("armed"), Some(PartitionFlag::Armed));
        assert_eq!(
            PartitionFlag::parse("alarm-in-memory"),
            Some(PartitionFlag::AlarmInMemory)
        );
        assert_eq!(PartitionFlag::parse("nonsense"), None);

        assert_eq!(ZoneFlag::parse("lowBattery"), Some(ZoneFlag::LowBattery));
        assert_eq!(ZoneFlag::parse("by-passed"), Some(ZoneFlag::ByPassed));
        assert_eq!(ZoneFlag::parse("nonsense"), None);
    }
}
