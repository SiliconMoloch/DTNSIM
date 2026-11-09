use crate::models::types::{SimTime, BundleId, NodeId};
use crate::models::eid::EndpointId;

#[derive(Debug)]
pub struct Bundle {
    pub id: 				BundleId,
    pub source_id: 			EndpointId,
    pub destination_id:		EndpointId,
	pub	previous_node_id:	Option<NodeId>,
    pub lifetime:			SimTime,
    pub creation_time: 		SimTime,
    pub payload: 			Vec<u8>,
    pub priority: 			u8,
    pub custody: 			bool,
	pub	hop_count:			u64,
}

impl Bundle {
	pub fn new() -> Self {
		Self {
			id: 				0,
			source_id: 			EndpointId::new(0, 0),
            destination_id:		EndpointId::new(0, 0),
			previous_node_id:	None,
            lifetime:			0,
            creation_time: 		0,
            payload: 			Vec::new(),
            priority: 			0,
            custody: 			false,
			hop_count:			0,
		}
	}
	pub fn size(&self) -> usize {
		self.payload.len()
	}
}
