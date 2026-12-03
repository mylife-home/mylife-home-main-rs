use super::MessageError;
use crate::gateway::command::Command;

/// Reads a data field in the order the specification tables lay it out.
///
/// Every read is bounds checked and [`Reader::finish`] insists the layout
/// consumed the whole field, so a field read at the wrong width shows up as a
/// parse error rather than as plausible values taken from the wrong offsets.
pub struct Reader<'a> {
    command: Command,
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub fn new(command: Command, data: &'a [u8]) -> Self {
        Self {
            command,
            data,
            position: 0,
        }
    }

    pub fn u8(&mut self) -> Result<u8, MessageError> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, MessageError> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    /// A three byte field, as addresses and backbone references are, table 48.
    pub fn u24(&mut self) -> Result<u32, MessageError> {
        let bytes = self.take(3)?;
        Ok(u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]))
    }

    pub fn u32(&mut self) -> Result<u32, MessageError> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn array<const COUNT: usize>(&mut self) -> Result<[u8; COUNT], MessageError> {
        let mut out = [0; COUNT];
        out.copy_from_slice(self.take(COUNT)?);

        Ok(out)
    }

    /// A fixed width field holding text padded with zeros.
    ///
    /// Names are entered on a remote control and come back as whatever bytes
    /// it sent, so an unconvertible one is replaced rather than failing the
    /// frame: a mangled name is more useful than no node.
    pub fn text(&mut self, width: usize) -> Result<String, MessageError> {
        let bytes = self.take(width)?;
        let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(width);

        Ok(String::from_utf8_lossy(&bytes[..end]).into_owned())
    }

    /// Checks the layout accounted for the whole field.
    pub fn finish(self) -> Result<(), MessageError> {
        let remaining = self.data.len() - self.position;

        if remaining > 0 {
            return Err(MessageError::Trailing {
                command: self.command,
                layout: self.position,
                remaining,
            });
        }

        Ok(())
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], MessageError> {
        let end = self.position + count;

        if end > self.data.len() {
            return Err(MessageError::Truncated {
                command: self.command,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_in_order_and_width() {
        let data = [0x01, 0x02, 0x03, 0x00, 0x00, 0x00, 0x04];
        let mut reader = Reader::new(Command::GetStateCfm, &data);

        assert_eq!(reader.u8().unwrap(), 0x01);
        assert_eq!(reader.u16().unwrap(), 0x0203);
        assert_eq!(reader.u32().unwrap(), 0x00000004);
        assert!(reader.finish().is_ok());
    }

    #[test]
    fn stops_at_the_end_of_the_field() {
        let data = [0x01];
        let mut reader = Reader::new(Command::GetStateCfm, &data);

        assert_eq!(
            reader.u16(),
            Err(MessageError::Truncated {
                command: Command::GetStateCfm,
                position: 0,
                needed: 2,
                available: 1,
            })
        );
    }

    #[test]
    fn reports_a_layout_that_left_bytes_behind() {
        let data = [0x01, 0x02];
        let mut reader = Reader::new(Command::GetStateCfm, &data);

        reader.u8().unwrap();

        assert_eq!(
            reader.finish(),
            Err(MessageError::Trailing {
                command: Command::GetStateCfm,
                layout: 1,
                remaining: 1,
            })
        );
    }

    #[test]
    fn trims_text_at_its_first_zero() {
        let mut data = [0; 8];
        data[..3].copy_from_slice(b"bed");

        let mut reader = Reader::new(Command::GetAllNodesInformationNtf, &data);

        assert_eq!(reader.text(8).unwrap(), "bed");
        assert!(reader.finish().is_ok());
    }
}
