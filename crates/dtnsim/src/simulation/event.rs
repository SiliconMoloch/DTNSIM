//! Events handled by the discrete-event engine.

use crate::time::SimTime;
use crate::types::{BundleId, NodeId};

#[derive(Debug, Clone)]
pub enum EventType {
    ContactStart {
        source: NodeId,
        destination: NodeId,
        data_rate_bps: f64,
        delay_ms: u64,
        end_time: SimTime,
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

    /// Parsed TTLs are not scheduled yet; the handler is already in place.
    #[allow(dead_code)]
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

/// Link state recorded when a contact opens; routing consumes it later.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Link {
    pub rate_bps: f64,
    pub delay_ms: u64,
    pub end_time: SimTime,
}

impl SimEvent {
    pub fn new(time: SimTime, kind: EventType) -> Self {
        Self { time, kind }
    }
}
