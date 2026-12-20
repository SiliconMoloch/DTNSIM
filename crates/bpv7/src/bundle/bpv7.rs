use crate::block::{CanonicalBlock, PrimaryBlock};
use cbor::CborEncoder;

pub trait BundleBlock {
    fn raw_data(&self) -> &[u8];
    fn encode_u64(&self, data: u64) -> Vec<u8> {
        CborEncoder::encode_u64(data)
    }
    fn encode_bytes_string(&self, data: &[u8]) -> Vec<u8> {
        CborEncoder::encode_byte_string(data)
    }
}

impl BundleBlock for PrimaryBlock {
    fn raw_data(&self) -> &[u8] {
        &[]
    }
}

impl BundleBlock for CanonicalBlock {
    fn raw_data(&self) -> &[u8] {
        self.data()
    }
}

#[derive(Debug)]
pub struct BundleBlocks {
    pub primary: PrimaryBlock,
    pub canonical_blocks: Vec<CanonicalBlock>,
}

impl BundleBlocks {
    pub fn new(creation_time: u64, sequence_number: u64) -> Self {
        Self {
            primary: PrimaryBlock::new(creation_time, sequence_number),
            canonical_blocks: vec![CanonicalBlock::new_payload(Vec::new())],
        }
    }

    pub fn payload_block(&self) -> &CanonicalBlock {
        self.canonical_blocks
            .iter()
            .find(|block| block.block_type().is_payload())
            .expect("BPv7 bundle must contain a payload block")
    }

    pub fn payload_block_mut(&mut self) -> &mut CanonicalBlock {
        self.canonical_blocks
            .iter_mut()
            .find(|block| block.block_type().is_payload())
            .expect("BPv7 bundle must contain a payload block")
    }

    pub fn as_blocks(&self) -> Vec<&dyn BundleBlock> {
        let mut blocks: Vec<&dyn BundleBlock> = Vec::with_capacity(1 + self.canonical_blocks.len());
        blocks.push(&self.primary);
        blocks.extend(
            self.canonical_blocks
                .iter()
                .map(|block| block as &dyn BundleBlock),
        );
        blocks
    }
}

#[derive(Debug)]
pub struct Bpv7 {
    pub bundle_blocks: BundleBlocks,
}

impl Bpv7 {
    pub fn new(creation_time: u64, sequence_number: u64) -> Self {
        Self {
            bundle_blocks: BundleBlocks::new(creation_time, sequence_number),
        }
    }
}
