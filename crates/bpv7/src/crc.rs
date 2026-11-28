use crate::crc_type::CrcType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crc {
    None,
    Crc16([u8; 2]),
    Crc32([u8; 4]),
}

impl Crc {
    pub fn from_code_and_bytes(code: u8, bytes: &[u8]) -> Option<Self> {
        match CrcType::from_u8(code)? {
            CrcType::None if bytes.is_empty() => Some(Self::None),
            CrcType::Crc16 if bytes.len() == 2 => {
                let mut value = [0; 2];
                value.copy_from_slice(bytes);
                Some(Self::Crc16(value))
            }
            CrcType::Crc32 if bytes.len() == 4 => {
                let mut value = [0; 4];
                value.copy_from_slice(bytes);
                Some(Self::Crc32(value))
            }
            _ => None,
        }
    }

    pub fn crc_type(&self) -> CrcType {
        match self {
            Self::None => CrcType::None,
            Self::Crc16(_) => CrcType::Crc16,
            Self::Crc32(_) => CrcType::Crc32,
        }
    }

    pub fn code(&self) -> u8 {
        self.crc_type().code()
    }

    pub fn value(&self) -> Option<&[u8]> {
        match self {
            Self::None => None,
            Self::Crc16(bytes) => Some(bytes.as_slice()),
            Self::Crc32(bytes) => Some(bytes.as_slice()),
        }
    }

    pub fn is_present(&self) -> bool {
        !matches!(self, Self::None)
    }
}
