//! Numeric boundaries used when choosing the CBOR argument width.

pub(crate) const DIRECT_ARG_MAX: u64 = 23;
pub(crate) const DIRECT_ARG_MAX_PLUS_ONE: u64 = DIRECT_ARG_MAX + 1;

pub(crate) const U8_MAX: u64 = u8::MAX as u64;
pub(crate) const U8_MAX_PLUS_ONE: u64 = U8_MAX + 1;

pub(crate) const U16_MAX: u64 = u16::MAX as u64;
pub(crate) const U16_MAX_PLUS_ONE: u64 = U16_MAX + 1;

pub(crate) const U32_MAX: u64 = u32::MAX as u64;
