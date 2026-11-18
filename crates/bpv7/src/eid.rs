//use crate::models::types::NodeId;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct EndpointId {
    pub node_id: u64, //NodeId,
    pub service_id: u64,
}

impl EndpointId {
    pub fn new(node_id: u64 /*NodeId*/, service_id: u64) -> Self {
        Self {
            node_id,
            service_id,
        }
    }
}
