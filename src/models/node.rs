use crate::models::types::NodeId;
use crate::models::bundle::Bundle;

#[derive(Debug)]
pub struct Node {
    pub id                  :	NodeId,
    pub storage             :   Vec<Bundle>,
    pub storage_capacity    :   usize,
    pub storage_used        :   usize,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            id:                 0,
            storage:            Vec::new(),
            storage_capacity:   0,
            storage_used:       0,
        }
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
	pub fn is_buffer_full(&self) -> bool {
		self.storage_used >= self.storage_capacity
	}

	pub fn add_bundle(&mut self, bundle: Bundle) -> bool {
		let size = bundle.size();

        if size > self.storage_capacity.saturating_sub(self.storage_used) {
            return false;
        }
        self.storage_used += size;
        self.storage.push(bundle);
        true
	}
}
