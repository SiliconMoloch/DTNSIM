use cbor::CborEncoder;

#[test]
fn test_encode_array() {
    let cases: Vec<(Vec<Vec<u8>>, Vec<u8>)> = vec![
        // Empty array
        (vec![], vec![0x80]),
        // One element
        (vec![vec![0x01]], vec![0x81, 0x01]),
        // Three integers
        (
            vec![vec![0x01], vec![0x02], vec![0x03]],
            vec![0x83, 0x01, 0x02, 0x03],
        ),
        // Mixed types: integer + text string
        (
            vec![vec![0x01], vec![0x61, 0x61]],
            vec![0x82, 0x01, 0x61, 0x61],
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(CborEncoder::encode_array(&input), expected);
    }
}

#[test]
fn test_encode_array_boundaries() {
    let cases = [
        (23, vec![0x97]),
        (24, vec![0x98, 0x18]),
        (255, vec![0x98, 0xFF]),
        (256, vec![0x99, 0x01, 0x00]),
    ];

    for (length, expected_header) in cases {
        let elements = vec![vec![0x00]; length];

        let encoded = CborEncoder::encode_array(&elements);

        assert_eq!(
            &encoded[..expected_header.len()],
            expected_header.as_slice(),
            "Failed for array length: {length}"
        );

        assert_eq!(encoded.len(), expected_header.len() + length);
    }
}

#[test]
fn test_encode_array_against_ciborium() {
    let values: Vec<Vec<u64>> = vec![
        vec![],
        vec![1],
        vec![1, 2, 3],
        vec![10, 20, 30, 40],
        vec![0; 24],
        vec![42; 256],
    ];

    for value in values {
        let encoded_elements: Vec<Vec<u8>> =
            value.iter().map(|&v| CborEncoder::encode_u64(v)).collect();

        let ours = CborEncoder::encode_array(&encoded_elements);

        let mut reference = Vec::new();
        ciborium::into_writer(&value, &mut reference).unwrap();

        assert_eq!(ours, reference);
    }
}

#[test]
fn test_encode_nested_array() {
    let inner =
        CborEncoder::encode_array(&[CborEncoder::encode_u64(2), CborEncoder::encode_u64(3)]);

    let outer = CborEncoder::encode_array(&[CborEncoder::encode_u64(1), inner]);

    assert_eq!(outer, vec![0x82, 0x01, 0x82, 0x02, 0x03]);
}
