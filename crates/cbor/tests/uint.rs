use cbor::CborEncoder;

#[test]
fn test_encode_u64_boundaries() {
    let cases = [
        (0, vec![0x00]),
        (23, vec![0x17]),
        (24, vec![0x18, 0x18]),
        (255, vec![0x18, 0xFF]),
        (256, vec![0x19, 0x01, 0x00]),
        (65535, vec![0x19, 0xFF, 0xFF]),
        (65536, vec![0x1A, 0x00, 0x01, 0x00, 0x00]),
        (u32::MAX as u64, vec![0x1A, 0xFF, 0xFF, 0xFF, 0xFF]),
        (
            u32::MAX as u64 + 1,
            vec![0x1B, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00],
        ),
    ];

    for (input, expected) in cases {
        let result = CborEncoder::encode_u64(input);

        assert_eq!(result, expected, "Failed for input: {input}");
    }
}

#[test]
fn test_encode_u64_against_ciborium() {
    let values = [
        0u64,
        10,
        23,
        24,
        255,
        256,
        65535,
        65536,
        u32::MAX as u64,
        u64::MAX,
    ];

    for value in values {
        let ours = CborEncoder::encode_u64(value);

        let mut reference = Vec::new();
        ciborium::into_writer(&value, &mut reference).unwrap();

        assert_eq!(ours, reference, "CBOR mismatch for value: {value}");
    }
}
