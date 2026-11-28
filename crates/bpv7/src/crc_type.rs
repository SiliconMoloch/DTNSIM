#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CrcType {
    None = 0,
    Crc16 = 1,
    Crc32 = 2,
}

impl CrcType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Crc16),
            2 => Some(Self::Crc32),
            _ => None,
        }
    }

    pub fn code(self) -> u8 {
        self as u8
    }
}
