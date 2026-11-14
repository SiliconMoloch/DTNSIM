use super::utils::shift_and_push;
use crate::models::block::{BundleBlock, PayloadBlock, PrimaryBlock};
use crate::models::bundle::Bpv7;

#[repr(u8)]
pub enum MajorType {
    UnsignedInt = 0 << 5, // 0b000_00000
    NegativeInt = 1 << 5, // 0b001_00000
    ByteString = 2 << 5,  // 0b010_00000
    TextString = 3 << 5,  // 0b011_00000
    Array = 4 << 5,       // 0b100_00000
    Map = 5 << 5,         // 0b101_00000
    Tag = 6 << 5,         // 0b110_00000
    SimpleFloat = 7 << 5, // 0b111_00000
}

const U8_MAX: u64 = u8::MAX as u64;
const U8_MAX_PLUS_ONE: u64 = U8_MAX + 1;

const U16_MAX: u64 = u16::MAX as u64;
const U16_MAX_PLUS_ONE: u64 = U16_MAX + 1;

const U32_MAX: u64 = u32::MAX as u64;
const U32_MAX_PLUS_ONE: u64 = U32_MAX + 1;

pub struct CborEncoder;

impl CborEncoder {
    pub fn encode_argument(major_type: MajorType, data: u64, encoded: &mut Vec<u8>) {
        let initial_byte = major_type as u8;

        match data {
            0..=23 => encoded.push(initial_byte | data as u8),
            24..=U8_MAX => {
                encoded.push(initial_byte | 24);
                shift_and_push(encoded, data, 0);
            }
            U8_MAX_PLUS_ONE..=U16_MAX => {
                encoded.push(initial_byte | 25);
                shift_and_push(encoded, data, 8);
            }
            U16_MAX_PLUS_ONE..=U32_MAX => {
                encoded.push(initial_byte | 26);
                shift_and_push(encoded, data, 24);
            }
            _ => {
                encoded.push(initial_byte | 27);
                shift_and_push(encoded, data, 56);
            }
        }
    }
    pub fn encode_u64(data: u64) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::UnsignedInt, data, &mut encoded);
        encoded
    }

    pub fn encode_bytes_string(data: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::ByteString, data.len() as u64, &mut encoded);
        encoded.extend_from_slice(data);
        encoded
    }
}
