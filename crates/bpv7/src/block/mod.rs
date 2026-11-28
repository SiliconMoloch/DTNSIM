pub mod canonical_block;
pub mod fragment_info;
pub mod primary_block;
// mod extension_block;
pub mod payload_block;

pub use self::canonical_block::{BlockProcessingFlags, BlockType, CanonicalBlock};
pub use self::fragment_info::FragmentInfo;
pub use self::primary_block::PrimaryBlock;
// pub use self::extension_block::ExtensionBlock;
pub use self::payload_block::PayloadBlock;

#[derive(Debug)]
pub enum BundleBlock {
    Primary(PrimaryBlock),
    //Extension(ExtensionBlock),
    Payload(PayloadBlock),
}
