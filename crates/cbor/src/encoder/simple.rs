use super::CborEncoder;

impl CborEncoder {
    pub fn encode_bool(value: bool, encoded: &mut Vec<u8>) {
        encoded.push(if value { 0xf5 } else { 0xf4 });
    }

    pub fn encode_null(encoded: &mut Vec<u8>) {
        encoded.push(0xf6);
    }

    pub fn encode_undefined(encoded: &mut Vec<u8>) {
        encoded.push(0xf7);
    }
}
