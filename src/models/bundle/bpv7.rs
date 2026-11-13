use crate::models::block::{PayloadBlock, PrimaryBlock};
use crate::models::cbor::CborEncode;
use crate::models::eid::EndpointId;
use crate::models::types::{BundleId, NodeId};

pub trait BundleBlock: CborEncode {
    fn raw_data(&self) -> &[u8];
}

impl BundleBlock for PrimaryBlock {
    fn raw_data(&self) -> &[u8] {
        &[]
    }
}

impl BundleBlock for PayloadBlock {
    fn raw_data(&self) -> &[u8] {
        self.as_slice()
    }
}

#[derive(Debug)]
pub struct BundleBlocks {
    pub primary: PrimaryBlock,
    pub payload: PayloadBlock,
}

impl BundleBlocks {
    pub fn as_blocks(&self) -> Vec<&dyn BundleBlock> {
        vec![&self.primary, &self.payload]
    }
}

#[derive(Debug)]
pub struct Bpv7 {
    pub bundle_blocks: BundleBlocks,
}

impl Bpv7 {
    pub fn new() -> Self {
        Self {
            bundle_blocks: BundleBlocks {
                primary: PrimaryBlock::new(),
                payload: PayloadBlock::new(),
            },
        }
    }
}
