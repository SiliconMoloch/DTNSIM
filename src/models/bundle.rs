use crate::models::block::ExtensionBlock;
use crate::models::block::PayloadBlock;
use crate::models::block::PrimaryBlock;
use crate::models::eid::EndpointId;
use crate::models::types::{BundleId, NodeId};

#[derive(Debug)]
pub struct Bundle {
    pub primary_block: PrimaryBlock,
    pub extensions_blocks: Vec<ExtensionBlock>,
    pub payload_block: PayloadBlock,

    pub id: BundleId,
    pub previous_node_id: Option<NodeId>,
    pub priority: u8,
    pub custody: bool,
    pub hop_count: u64,
}

impl Bundle {
    pub fn new() -> Self {
        Self {
            primary_block: PrimaryBlock {
                source_id: EndpointId::new(0, 0),
                destination_id: EndpointId::new(0, 0),
                lifetime: 0,
                creation_time: 0,
            },
            extensions_blocks: Vec::new(),
            payload_block: Vec::new(),

            id: 0,
            previous_node_id: None,
            priority: 0,
            custody: false,
            hop_count: 0,
        }
    }
    pub fn size(&self) -> usize {
        self.payload_block.len()
    }
}
