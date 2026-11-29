use crate::simulation::SimEngine;
use crate::types::NodeId;

impl SimEngine {
    pub fn resolve_node(&self, raw: &str) -> Option<NodeId> {
        if let Some(id) = self.node_mapping.get(raw) {
            return Some(*id);
        }
        raw.split('.')
            .next()
            .and_then(|prefix| self.node_mapping.get(prefix))
            .copied()
    }
}
