use super::CborEncoder;
use crate::major_type::MajorType;

impl CborEncoder {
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
}
