use crate::types::NodeId;
use bpv7::bundle::Bpv7;

#[derive(Debug)]
pub struct Node {
    /// Internal id kept for future routing decisions.
    #[allow(dead_code)]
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
