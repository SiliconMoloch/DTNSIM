use super::CborEncoder;

impl CborEncoder {
    pub fn encode_f32(value: f32, encoded: &mut Vec<u8>) {
        encoded.push(0xfa);
        encoded.extend_from_slice(&value.to_bits().to_be_bytes());
    }

    pub fn encode_f64(value: f64, encoded: &mut Vec<u8>) {
        encoded.push(0xfb);
        encoded.extend_from_slice(&value.to_bits().to_be_bytes());
    }
}
