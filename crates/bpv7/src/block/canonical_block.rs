use crate::crc::Crc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockType(u64);

impl BlockType {
    pub const PAYLOAD: Self = Self(1);
    pub const PREVIOUS_NODE: Self = Self(6);
    pub const BUNDLE_AGE: Self = Self(7);
    pub const HOP_COUNT: Self = Self(10);
    pub const BLOCK_INTEGRITY: Self = Self(11);
    pub const BLOCK_CONFIDENTIALITY: Self = Self(12);

    pub fn from_u64(value: u64) -> Self {
        Self(value)
    }

    pub fn code(&self) -> u64 {
        self.0
    }

    pub fn is_payload(&self) -> bool {
        *self == Self::PAYLOAD
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockProcessingFlags(u64);

impl BlockProcessingFlags {
    const REPLICATE_IN_EVERY_FRAGMENT: u64 = 1 << 0;
    const REPORT_IF_UNPROCESSABLE: u64 = 1 << 1;
    const DELETE_BUNDLE_IF_UNPROCESSABLE: u64 = 1 << 2;
    const DISCARD_BLOCK_IF_UNPROCESSABLE: u64 = 1 << 4;

    pub fn new() -> Self {
        Self(0)
    }

    pub fn bits(&self) -> u64 {
        self.0
    }

    pub fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    pub fn replicate_in_every_fragment(&self) -> bool {
        (self.0 & Self::REPLICATE_IN_EVERY_FRAGMENT) != 0
    }

    pub fn report_if_unprocessable(&self) -> bool {
        (self.0 & Self::REPORT_IF_UNPROCESSABLE) != 0
    }

    pub fn delete_bundle_if_unprocessable(&self) -> bool {
        (self.0 & Self::DELETE_BUNDLE_IF_UNPROCESSABLE) != 0
    }

    pub fn discard_block_if_unprocessable(&self) -> bool {
        (self.0 & Self::DISCARD_BLOCK_IF_UNPROCESSABLE) != 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalBlock {
    block_type: BlockType,
    number: u64,
    flags: BlockProcessingFlags,
    crc: Crc,
    data: Vec<u8>,
}

impl CanonicalBlock {
    pub fn new_payload(data: Vec<u8>) -> Self {
        Self {
            block_type: BlockType::PAYLOAD,
            number: 1,
            flags: BlockProcessingFlags::new(),
            crc: Crc::None,
            data,
        }
    }

    pub fn new_extension(block_type: BlockType, number: u64, data: Vec<u8>) -> Option<Self> {
        if number == 0 || number == 1 {
            return None;
        }
        Some(Self {
            block_type,
            number,
            flags: BlockProcessingFlags::new(),
            crc: Crc::None,
            data,
        })
    }

    pub fn block_type(&self) -> BlockType {
        self.block_type
    }

    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn flags(&self) -> BlockProcessingFlags {
        self.flags
    }

    pub fn crc(&self) -> Crc {
        self.crc
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
