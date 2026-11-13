use crate::models::block::PayloadBlock;
use crate::models::block::PrimaryBlock;
use crate::models::eid::EndpointId;
use crate::models::types::{BundleId, NodeId};

#[derive(Debug)]
pub struct Bpv7 {
    pub primary_block: PrimaryBlock,
    //pub extensions_blocks: Vec<ExtensionBlock>,
    pub payload_block: PayloadBlock,
}

impl Bpv7 {
    pub fn new() -> Self {
        Self {
            primary_block: PrimaryBlock::new(),
            //extensions_blocks: Vec::new(),
            payload_block: Vec::new(),
        }
    }
}
