#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MajorType {
    UnsignedInt = 0 << 5, // 0b000_00000
    NegativeInt = 1 << 5, // 0b001_00000
    ByteString = 2 << 5,  // 0b010_00000
    TextString = 3 << 5,  // 0b011_00000
    Array = 4 << 5,       // 0b100_00000
    Map = 5 << 5,         // 0b101_00000
    Tag = 6 << 5,         // 0b110_00000
    SimpleFloat = 7 << 5, // 0b111_00000
}
