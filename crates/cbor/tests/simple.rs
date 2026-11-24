#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_bool_false() {
        let mut encoded = Vec::new();

        encode_bool(false, &mut encoded);

        assert_eq!(encoded, vec![0xf4]);
    }

    #[test]
    fn test_encode_bool_true() {
        let mut encoded = Vec::new();

        encode_bool(true, &mut encoded);

        assert_eq!(encoded, vec![0xf5]);
    }

    #[test]
    fn test_encode_null() {
        let mut encoded = Vec::new();

        encode_null(&mut encoded);

        assert_eq!(encoded, vec![0xf6]);
    }

    #[test]
    fn test_encode_undefined() {
        let mut encoded = Vec::new();

        encode_undefined(&mut encoded);

        assert_eq!(encoded, vec![0xf7]);
    }

    #[test]
    fn test_encode_all_simple_values() {
        let mut encoded = Vec::new();

        encode_bool(false, &mut encoded);
        encode_bool(true, &mut encoded);
        encode_null(&mut encoded);
        encode_undefined(&mut encoded);

        assert_eq!(
            encoded,
            vec![0xf4, 0xf5, 0xf6, 0xf7]
        );
    }
}
