use crate::models::block::{PayloadBlock, PrimaryBlock};
use crate::models::bundle::Bpv7;

#[repr(u8)]
pub enum MajorType {
    UnsignedInt = 0 << 5,
    NegativeInt = 1 << 5,
    ByteString = 2 << 5,
    TextString = 3 << 5,
    Array = 4 << 5,
    Map = 5 << 5,
    Tag = 6 << 5,
    SimpleFloat = 7 << 5,
}

pub trait CborEncode {
    fn encode(&self) -> Vec<u8>;
}

impl CborEncode for PrimaryBlock {
    fn encode(&self) -> Vec<u8> {
        Vec::new()
    }
}

impl CborEncode for PayloadBlock {
    fn encode(&self) -> Vec<u8> {
        self.clone()
    }
}
