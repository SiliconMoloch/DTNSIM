#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum CrcType {
    None = 0,
    Crc16 = 1,
    Crc32 = 2,
}
