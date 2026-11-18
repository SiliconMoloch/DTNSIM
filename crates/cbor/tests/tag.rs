use cbor::CborEncoder;

#[test]
fn test_encode_tag_1() {
    let data = CborEncoder::encode_u64(1000);

    let encoded = CborEncoder::encode_tag(1, &data);

    assert_eq!(encoded, vec![0xC1, 0x19, 0x03, 0xE8]);
}

#[test]
fn test_encode_tag_2() {
    let data = CborEncoder::encode_byte_string(&[]);

    let encoded = CborEncoder::encode_tag(2, &data);

    assert_eq!(encoded, vec![0xC2, 0x40]);
}

#[test]
fn test_encode_tag_256() {
    let data = CborEncoder::encode_u64(42);

    let encoded = CborEncoder::encode_tag(256, &data);

    assert_eq!(encoded, vec![0xD9, 0x01, 0x00, 0x18, 0x2A]);
}
