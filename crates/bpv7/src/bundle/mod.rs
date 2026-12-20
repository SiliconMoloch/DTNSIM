pub mod bpv7;
pub mod bundle_control_flags;

pub use self::bpv7::*;
pub use self::bundle_control_flags::BundleControlFlags;

#[derive(Debug, PartialEq, Eq)]
pub enum BundleError {
    MissingPayloadBlock,
    MultiplePayloadBlocks,
    PayloadNotLast,
    InvalidBlockNumber,
    DuplicateBlockNumber,
}
