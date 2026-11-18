use cbor::CborEncoder;

#[test]
fn test_encode_map() {
    let cases: Vec<(Vec<(Vec<u8>, Vec<u8>)>, Vec<u8>)> = vec![
        // Empty map
        (vec![], vec![0xA0]),
        // One entry
        (vec![(vec![0x01], vec![0x02])], vec![0xA1, 0x01, 0x02]),
        // Two entries
        (
            vec![(vec![0x01], vec![0x02]), (vec![0x03], vec![0x04])],
            vec![0xA2, 0x01, 0x02, 0x03, 0x04],
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(CborEncoder::encode_map(&input), expected);
    }
}

#[test]
fn test_encode_map_mixed_types() {
    let entries = vec![
        (
            CborEncoder::encode_text_string("name"),
            CborEncoder::encode_text_string("Alice"),
        ),
        (
            CborEncoder::encode_text_string("age"),
            CborEncoder::encode_u64(25),
        ),
    ];

    let encoded = CborEncoder::encode_map(&entries);

    assert_eq!(
        encoded,
        vec![
            0xA2, 0x64, b'n', b'a', b'm', b'e', 0x65, b'A', b'l', b'i', b'c', b'e', 0x63, b'a',
            b'g', b'e', 0x18, 0x19,
        ]
    );
}

#[test]
fn test_encode_empty_map() {
    let entries: Vec<(Vec<u8>, Vec<u8>)> = vec![];

    let encoded = CborEncoder::encode_map(&entries);

    assert_eq!(encoded, vec![0xA0]);
}
