use serde::Deserialize;
use crate::models::eid::EndpointId;

// Mirror for nodes.json
#[derive(Debug, Deserialize)]
pub struct EsaNode {
    pub node_label: String,
    pub node_name:  String,
    pub node_id:    EndpointId,
}

// Mirror for traffic.json
#[derive(Debug, Deserialize)]
pub struct EsaTraffic {
    pub info:       String,
    pub src:        u64,
    pub dst:        EndpointId,
    pub start_time: u64,
    pub end_time:   i64,
    pub adu_size:   usize,
    pub interval:   u64,
    pub ttl:        u64,
}

// Mirror for *_contacts.csv
#[derive(Debug, Deserialize)]
pub struct EsaContact {
    pub source:         String,
    pub destination:    String,
    pub contact_start:  u64,
    pub contact_end:    i64,
    pub data_rate:      u64,
    pub delay:          u64,
    pub link_type:      String,
}
