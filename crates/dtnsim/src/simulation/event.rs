use crate::time::SimTime;
use crate::types::{BundleId, NodeId};

#[derive(Debug, Clone)]
pub enum EventType {
    ContactStart {
        source: NodeId,
        destination: NodeId,
    },

    ContactEnd {
        source: NodeId,
        destination: NodeId,
    },

    BundleGeneration {
        source: NodeId,
        destination: NodeId,
        size: usize,
    },

    BundleExpiration {
        node: NodeId,
        bundle_id: BundleId,
    },

    TransferComplete {
        source: NodeId,
        destination: NodeId,
        bundle_id: BundleId,
    },
}

#[derive(Debug, Clone)]
pub struct SimEvent {
    pub time: SimTime,
    pub kind: EventType,
}

impl SimEvent {
    pub fn new(time: SimTime, kind: EventType) -> Self {
        Self { time, kind }
    }
}
