use crate::models::types::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointId {
    pub node_id: NodeId,
    pub service_id: u64,
}

impl EndpointId {
	pub fn new (node_id: NodeId, service_id: u64) -> Self {
		Self {
			node_id,
			service_id
		}
	}
}
