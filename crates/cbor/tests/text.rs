use cbor::CborEncoder;

#[test]
fn test_encode_text_string() {
    let cases = [
        ("", vec![0x60]),
        ("a", vec![0x61, 0x61]),
        ("hello", vec![0x65, 0x68, 0x65, 0x6C, 0x6C, 0x6F]),
        ("é", vec![0x62, 0xC3, 0xA9]),
    ];

    for (input, expected) in cases {
        assert_eq!(
            CborEncoder::encode_text_string(input),
            expected,
            "Failed for input: {input}"
        );
    }
}

#[test]
fn test_encode_text_string_against_ciborium() {
    let values = ["", "hello", "é", "こんにちは", "Bonjour 🌍"];

    for value in values {
        let ours = CborEncoder::encode_text_string(value);

        let mut reference = Vec::new();
        ciborium::into_writer(value, &mut reference).unwrap();

        assert_eq!(ours, reference, "Mismatch for: {value}");
    }
}
