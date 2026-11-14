use crate::models::block::{PayloadBlock, PrimaryBlock};
use crate::models::cbor::CborEncoder;
use crate::models::eid::EndpointId;
use crate::models::types::{BundleId, NodeId};

pub trait BundleBlock {
    fn raw_data(&self) -> &[u8];
    fn encode_u64(&self, data: u64) -> Vec<u8> {
        CborEncoder::encode_u64(data)
    }
    fn encode_bytes_string(&self, data: &[u8]) -> Vec<u8> {
        CborEncoder::encode_bytes_string(data)
    }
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
