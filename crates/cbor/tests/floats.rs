
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_f32() {
        let mut encoded = Vec::new();

        encode_f32(1.0, &mut encoded);

        assert_eq!(
            encoded,
            vec![0xfa, 0x3f, 0x80, 0x00, 0x00]
        );
    }

    #[test]
    fn test_encode_f64() {
        let mut encoded = Vec::new();

        encode_f64(1.0, &mut encoded);

        assert_eq!(
            encoded,
            vec![0xfb, 0x3f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn test_encode_f32_infinity() {
        let mut encoded = Vec::new();

        encode_f32(f32::INFINITY, &mut encoded);

        assert_eq!(
            encoded,
            vec![0xfa, 0x7f, 0x80, 0x00, 0x00]
        );
    }

    #[test]
    fn test_encode_f64_negative_infinity() {
        let mut encoded = Vec::new();

        encode_f64(f64::NEG_INFINITY, &mut encoded);

        assert_eq!(
            encoded,
            vec![0xfb, 0xff, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn test_encode_f32_nan() {
        let mut encoded = Vec::new();

        encode_f32(f32::NAN, &mut encoded);

        assert_eq!(encoded[0], 0xfa);
        assert!(f32::from_bits(u32::from_be_bytes(
            encoded[1..5].try_into().unwrap()
        )).is_nan());
    }
}
