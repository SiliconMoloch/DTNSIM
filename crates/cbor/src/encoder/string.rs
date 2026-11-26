use super::CborEncoder;
use crate::major_type::MajorType;

impl CborEncoder {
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
}
