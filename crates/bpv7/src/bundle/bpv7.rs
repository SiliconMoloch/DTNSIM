use crate::block::{CanonicalBlock, PrimaryBlock};
use crate::bundle::BundleError;
use cbor::CborEncoder;
use std::collections::HashSet;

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

    pub fn validate(&self) -> Result<(), BundleError> {
        let mut block_numbers = HashSet::new();
        let mut has_payload_block = false;

        for (index, block) in self.canonical_blocks.iter().enumerate() {
            let number = block.number();

            if !block_numbers.insert(number) {
                return Err(BundleError::DuplicateBlockNumber);
            }

            if block.block_type().is_payload() {
                if has_payload_block {
                    return Err(BundleError::MultiplePayloadBlocks);
                }

                if number != 1 {
                    return Err(BundleError::InvalidBlockNumber);
                }

                if index != self.canonical_blocks.len() - 1 {
                    return Err(BundleError::PayloadNotLast);
                }

                has_payload_block = true;
            } else if number <= 1 {
                return Err(BundleError::InvalidBlockNumber);
            }
        }

        if !has_payload_block {
            return Err(BundleError::MissingPayloadBlock);
        }

        Ok(())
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
