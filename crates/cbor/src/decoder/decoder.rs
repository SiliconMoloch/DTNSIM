use super::CborDecoder;
use crate::MajorType;

impl CborDecoder {
    pub fn split_initial_byte(byte: u8) -> (u8, u8) {
        (byte >> 5, byte & 0b000_11111)
    }

    pub fn get_major_type(byte: u8) -> MajorType {
        match Self::split_initial_byte(byte).0 {
            0 => MajorType::UnsignedInt,
            1 => MajorType::NegativeInt,
            2 => MajorType::ByteString,
            3 => MajorType::TextString,
            4 => MajorType::Array,
            5 => MajorType::Map,
            6 => MajorType::Tag,
            7 => MajorType::SimpleFloat,
            _ => unreachable!("three bits can only produce 0..=7"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_initial_byte() {
        assert_eq!(
            CborDecoder::split_initial_byte(0b100_00011),
            (0b100, 0b00011)
        );
        assert_eq!(
            CborDecoder::split_initial_byte(0b000_11000),
            (0b000, 0b11000)
        );
        assert_eq!(
            CborDecoder::split_initial_byte(0b111_10101),
            (0b111, 0b10101)
        );
    }

    #[test]
    fn maps_major_type_bits() {
        assert_eq!(CborDecoder::get_major_type(0b100_00011), MajorType::Array);
        assert_eq!(
            CborDecoder::get_major_type(0b010_00001),
            MajorType::ByteString
        );
        assert_eq!(
            CborDecoder::get_major_type(0b111_10101),
            MajorType::SimpleFloat
        );
    }
}
