//! ESA scenario model.
//!
//! Some fields are parsed for scenario fidelity but not consumed by the
//! simplified simulation yet; they are kept so loaded data stays complete.
#![allow(dead_code)]

use serde::Deserialize;

// nodes.json
#[derive(Debug, Deserialize, Clone)]
pub struct EsaNode {
    pub node_label: String,
    pub node_name: String,
    pub node_id: String,
}

// traffic.json
#[derive(Debug, Deserialize, Clone)]
pub struct EsaTraffic {
    pub info: String,
    pub src: String,
    pub dst: String,
    pub start_time: u64,
    pub end_time: i64,
    pub adu_size: usize,
    pub interval: u64,
    #[serde(default)]
    pub ttl: Option<u64>,
}

// policy.json
#[derive(Debug, Deserialize, Clone)]
pub struct EsaPolicy {
    pub info: String,
    pub policy_target: String,
    pub src: String,
    pub dst: String,
    pub link_restrictions: Vec<String>,
}

// *.csv
#[derive(Debug, Deserialize, Clone)]
pub struct EsaContact {
    pub source: String,
    pub destination: String,

    #[serde(rename = "contact_start(s)")]
    pub contact_start: f64,

    #[serde(rename = "contact_end(s)")]
    pub contact_end: f64,

    #[serde(rename = "data_rate(bps)")]
    pub data_rate: f64,

    #[serde(rename = "delay(s)")]
    pub delay: f64,

    #[serde(rename = "link_type ")]
    pub link_type: String,
}

#[derive(Debug, Clone)]
pub struct EsaPContact(pub EsaContact);
#[derive(Debug, Clone)]
pub struct EsaAContact(pub EsaContact);
#[derive(Debug, Clone)]
pub struct EsaVisibility(pub EsaContact);
