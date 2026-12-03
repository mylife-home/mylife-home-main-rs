//! What the panel says without being asked.

use super::super::codec::{CodecError, Reader};
use super::super::varbytes::VarBytes;

/// Something wrong with one device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub device_type: VarBytes,
    pub trouble_type: VarBytes,
    pub device_number: VarBytes,
    pub status: u8,
}

/// Everything currently wrong, which arrives as one notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TroubleDetail {
    pub troubles: Vec<Trouble>,
}

impl TroubleDetail {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        let mut troubles = Vec::new();

        // The notification runs to the end of the command rather than
        // counting what it carries.
        while !reader.is_empty() {
            troubles.push(Trouble {
                device_type: reader.var_bytes()?,
                trouble_type: reader.var_bytes()?,
                device_number: reader.var_bytes()?,
                status: reader.u8()?,
            });
        }

        Ok(Self { troubles })
    }
}

/// Someone entered or left an access level at a keypad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessLevelLeadInOut {
    pub partition: VarBytes,
    pub kind: u8,
    pub user: VarBytes,
    pub access: u8,
    pub mode: u8,
    pub date: u32,
}

impl AccessLevelLeadInOut {
    pub fn read(reader: &mut Reader<'_>) -> Result<Self, CodecError> {
        Ok(Self {
            partition: reader.var_bytes()?,
            kind: reader.u8()?,
            user: reader.var_bytes()?,
            access: reader.u8()?,
            mode: reader.u8()?,
            date: u32::from(reader.u16()?) << 16 | u32::from(reader.u16()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_trouble_the_notification_carries() {
        let data = [
            1, 1, 1, 5, 1, 7, 1, // a zone trouble
            1, 2, 1, 6, 1, 9, 0, // and another
        ];

        let mut reader = Reader::new(&data);
        let detail = TroubleDetail::read(&mut reader).unwrap();

        assert_eq!(detail.troubles.len(), 2);
        assert_eq!(detail.troubles[0].device_type.number(), Some(1));
        assert_eq!(detail.troubles[0].device_number.number(), Some(7));
        assert_eq!(detail.troubles[0].status, 1);
        assert_eq!(detail.troubles[1].status, 0);
    }

    #[test]
    fn reads_a_notification_carrying_nothing() {
        let mut reader = Reader::new(&[]);

        assert!(
            TroubleDetail::read(&mut reader)
                .unwrap()
                .troubles
                .is_empty()
        );
    }

    #[test]
    fn refuses_a_trouble_cut_short() {
        let data = [1, 1, 1, 5];
        let mut reader = Reader::new(&data);

        assert!(TroubleDetail::read(&mut reader).is_err());
    }

    #[test]
    fn reads_an_access_level_event() {
        let data = [1, 1, 2, 1, 7, 0, 1, 0x4B, 0x29, 0xAF, 0x46];
        let mut reader = Reader::new(&data);
        let event = AccessLevelLeadInOut::read(&mut reader).unwrap();

        assert!(reader.finish().is_ok());
        assert_eq!(event.partition.number(), Some(1));
        assert_eq!(event.user.number(), Some(7));
        assert_eq!(event.date, 0x4B29AF46);
    }
}
