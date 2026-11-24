use cbor::CborEncoder;

#[test]
fn test_encode_f32() {
    let mut encoded = Vec::new();

    CborEncoder::encode_f32(1.0, &mut encoded);

    assert_eq!(encoded, vec![0xfa, 0x3f, 0x80, 0x00, 0x00]);
}

#[test]
fn test_encode_f64() {
    let mut encoded = Vec::new();

    CborEncoder::encode_f64(1.0, &mut encoded);

    assert_eq!(
        encoded,
        vec![0xfb, 0x3f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn test_encode_f32_infinity() {
    let mut encoded = Vec::new();

    CborEncoder::encode_f32(f32::INFINITY, &mut encoded);

    assert_eq!(encoded, vec![0xfa, 0x7f, 0x80, 0x00, 0x00]);
}

#[test]
fn test_encode_f64_negative_infinity() {
    let mut encoded = Vec::new();

    CborEncoder::encode_f64(f64::NEG_INFINITY, &mut encoded);

    assert_eq!(
        encoded,
        vec![0xfb, 0xff, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn test_encode_f32_nan() {
    let mut encoded = Vec::new();

    CborEncoder::encode_f32(f32::NAN, &mut encoded);

    assert_eq!(encoded[0], 0xfa);
    assert!(f32::from_bits(u32::from_be_bytes(encoded[1..5].try_into().unwrap())).is_nan());
}


#[test]
fn test_encode_f32_against_ciborium() {
    let values = [
        3.1415927_f32,
        1.0001,
        123.456,
        -3.1415927,
        0.00012345,
        65505.0,
    ];

    for value in values {
        let mut ours = Vec::new();
        CborEncoder::encode_f32(value, &mut ours);

        let mut reference = Vec::new();
        ciborium::into_writer(&value, &mut reference).unwrap();

        if value.is_nan() {
            assert_eq!(ours[0], reference[0]);
            assert!(f32::from_bits(
                u32::from_be_bytes(ours[1..5].try_into().unwrap())
            ).is_nan());
        } else {
            assert_eq!(
                ours,
                reference,
                "Mismatch for f32 value: {value}"
            );
        }
    }
}

#[test]
fn test_encode_f64_against_ciborium() {
    let values = [
        3.141592653589793_f64,
        1.0000000000000002,
        123.456789123,
        -3.141592653589793,
        0.000123456789,
        65505.123456789,
    ];

    for value in values {
        let mut ours = Vec::new();
        CborEncoder::encode_f64(value, &mut ours);

        let mut reference = Vec::new();
        ciborium::into_writer(&value, &mut reference).unwrap();

        if value.is_nan() {
            assert_eq!(ours[0], reference[0]);
            assert!(f64::from_bits(
                u64::from_be_bytes(ours[1..9].try_into().unwrap())
            ).is_nan());
        } else {
            assert_eq!(
                ours,
                reference,
                "Mismatch for f64 value: {value}"
            );
        }
    }
}
