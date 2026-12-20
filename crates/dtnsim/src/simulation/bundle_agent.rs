//! Bundle storage lifecycle for one DTN node.

use crate::node::Node;
use bpv7::bundle::Bpv7;

#[derive(Debug)]
pub struct BundleAgent {
    pub node: Node,
}

impl BundleAgent {
    pub fn new(node: Node) -> Self {
        Self { node }
    }

    pub fn has_storage_space(&self, required: usize) -> bool {
        self.node
            .storage_used
            .checked_add(required)
            .is_some_and(|total| total <= self.node.storage_capacity)
    }

    /// Stores a bundle, or returns it boxed when capacity is exhausted.
    pub fn receive_bundle(&mut self, bundle: Bpv7) -> Result<(), Box<Bpv7>> {
        let required = bundle.bundle_blocks.payload_block().len();

        if !self.has_storage_space(required) {
            return Err(Box::new(bundle));
        }

        self.node.storage_used += required;
        self.node.storage.push(bundle);

        Ok(())
    }

    pub fn delete_bundle(&mut self, index: usize) -> bool {
        if index >= self.node.storage.len() {
            return false;
        }

        let bundle = self.node.storage.remove(index);
        let size = bundle.bundle_blocks.payload_block().len();

        self.node.storage_used = self.node.storage_used.saturating_sub(size);

        true
    }
}
