use cbor::CborEncoder;

#[test]
fn test_encode_bytes_string() {
    let cases: &[(&[u8], Vec<u8>)] = &[
        // Empty byte string
        (&[], vec![0x40]),
        // One byte
        (&[0x01], vec![0x41, 0x01]),
        // Three bytes
        (&[0x01, 0x02, 0x03], vec![0x43, 0x01, 0x02, 0x03]),
        // Maximum inline length
        (&[0xAA; 23], {
            let mut expected = vec![0x57];
            expected.extend_from_slice(&[0xAA; 23]);
            expected
        }),
        // First length requiring an additional byte
        (&[0xBB; 24], {
            let mut expected = vec![0x58, 0x18];
            expected.extend_from_slice(&[0xBB; 24]);
            expected
        }),
        // Two-byte length
        (&[0xCC; 256], {
            let mut expected = vec![0x59, 0x01, 0x00];
            expected.extend_from_slice(&[0xCC; 256]);
            expected
        }),
    ];

    for (input, expected) in cases {
        assert_eq!(
            CborEncoder::encode_byte_string(input),
            *expected,
            "Failed for input of length: {}",
            input.len()
        );
    }
}

#[test]
fn test_encode_bytes_string_against_ciborium() {
    let values: Vec<Vec<u8>> = vec![
        vec![],
        vec![0x01],
        vec![0x01, 0x02, 0x03],
        vec![0xFF; 23],
        vec![0xFF; 24],
        vec![0xAA; 255],
        vec![0xBB; 256],
        vec![0xCC; 65536],
    ];

    for value in values {
        let ours = CborEncoder::encode_byte_string(&value);

        let mut reference = Vec::new();
        ciborium::into_writer(&serde_bytes::Bytes::new(&value), &mut reference).unwrap();

        assert_eq!(
            ours,
            reference,
            "Mismatch for byte string of length: {}",
            value.len()
        );
    }
}
