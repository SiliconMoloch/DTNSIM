use super::CborEncoder;
use crate::major_type::MajorType;

impl CborEncoder {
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
}
