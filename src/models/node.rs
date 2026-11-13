use crate::models::bundle::Bpv7;
use crate::models::types::NodeId;

#[derive(Debug)]
pub struct Node {
    pub id: NodeId,
    pub storage: Vec<Bpv7>,
    pub storage_capacity: usize,
    pub storage_used: usize,
}

impl Default for Node {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl Node {
    pub fn new(id: NodeId, capacity: usize) -> Self {
        Self {
            id,
            storage: Vec::new(),
            storage_capacity: capacity,
            storage_used: 0,
        }
    }
}
