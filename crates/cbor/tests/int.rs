use cbor::CborEncoder;

#[test]
fn test_encode_i64() {
    let cases = [
        (-1, vec![0x20]),
        (-2, vec![0x21]),
        (-10, vec![0x29]),
        (-100, vec![0x38, 0x63]),
        (0, vec![0x00]),
        (1, vec![0x01]),
        (10, vec![0x0A]),
    ];

    for (input, expected) in cases {
        assert_eq!(
            CborEncoder::encode_i64(input),
            expected,
            "Failed for input: {input}"
        );
    }
}

#[test]
fn test_encode_i64_against_ciborium() {
    let values = [
        i64::MIN,
        -65536,
        -256,
        -255,
        -24,
        -23,
        -2,
        -1,
        0,
        1,
        23,
        24,
        255,
        256,
        i64::MAX,
    ];

    for value in values {
        let ours = CborEncoder::encode_i64(value);

        let mut reference = Vec::new();
        ciborium::into_writer(&value, &mut reference).unwrap();

        assert_eq!(ours, reference, "Mismatch for {value}");
    }
}
