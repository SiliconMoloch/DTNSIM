use crate::major_type::MajorType;
use crate::utils::shift_and_push;

const U8_MAX: u64 = u8::MAX as u64;
const U8_MAX_PLUS_ONE: u64 = U8_MAX + 1;

const U16_MAX: u64 = u16::MAX as u64;
const U16_MAX_PLUS_ONE: u64 = U16_MAX + 1;

const U32_MAX: u64 = u32::MAX as u64;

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

    pub fn encode_i64(data: i64) -> Vec<u8> {
        let mut encoded = Vec::new();

        if data >= 0 {
            Self::encode_argument(MajorType::UnsignedInt, data as u64, &mut encoded);
        } else {
            let argument = (-1i128 - data as i128) as u64;

            Self::encode_argument(MajorType::NegativeInt, argument, &mut encoded);
        }
        encoded
    }

    pub fn encode_byte_string(data: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::ByteString, data.len() as u64, &mut encoded);
        encoded.extend_from_slice(data);
        encoded
    }

    pub fn encode_text_string(data: &str) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::TextString, data.len() as u64, &mut encoded);
        encoded.extend_from_slice(data.as_bytes());
        encoded
    }

    pub fn encode_array(elements: &[Vec<u8>]) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::Array, elements.len() as u64, &mut encoded);

        for element in elements {
            encoded.extend_from_slice(element);
        }

        encoded
    }

    pub fn encode_map(entries: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::Map, entries.len() as u64, &mut encoded);
        for (key, value) in entries {
            encoded.extend_from_slice(key);
            encoded.extend_from_slice(value);
        }
        encoded
    }

    pub fn encode_tag(tag: u64, data: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();

        Self::encode_argument(MajorType::Tag, tag, &mut encoded);
        encoded.extend_from_slice(data);
        encoded
    }

    pub fn encode_f32(value: f32, encoded: &mut Vec<u8>) {
        encoded.push(0xfa);
        encoded.extend_from_slice(&value.to_bits().to_be_bytes());
    }

    pub fn encode_f64(value: f64, encoded: &mut Vec<u8>) {
        encoded.push(0xfb);
        encoded.extend_from_slice(&value.to_bits().to_be_bytes());
    }

    pub fn encode_bool(value: bool, encoded: &mut Vec<u8>) {
        encoded.push(if value { 0xf5 } else { 0xf4 });
    }

    pub fn encode_null(encoded: &mut Vec<u8>) {
        encoded.push(0xf6)
    }

    pub fn encode_undefined(encoded: &mut Vec<u8>) {
        encoded.push(0xf7);
    }
}
