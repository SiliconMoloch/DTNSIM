#[derive(Debug, Clone, PartialEq)]
pub enum CborValue {
    UInt(u64),
    NegativeInt(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<CborValue>),
    Map(Vec<(CborValue, CborValue)>),
    Tag(u64, Box<CborValue>),
    Simple(u8),
    Float16(u16),
    Float32(f32),
    Float64(f64),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_build_nested_values() {
        let value = CborValue::Array(vec![
            CborValue::UInt(1),
            CborValue::Text("a".to_string()),
            CborValue::Tag(2, Box::new(CborValue::Bytes(vec![0xaa]))),
        ]);

        let expected = CborValue::Array(vec![
            CborValue::UInt(1),
            CborValue::Text("a".to_string()),
            CborValue::Tag(2, Box::new(CborValue::Bytes(vec![0xaa]))),
        ]);

        assert_eq!(value, expected);
    }
}
