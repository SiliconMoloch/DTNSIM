use crate::models::eid::EndpointId;
use serde::Deserialize;
use std::env;
use std::path::{Path, PathBuf};

// Mirror for nodes.json
#[derive(Debug, Deserialize)]
pub struct EsaNode {
    pub node_label: String,
    pub node_name: String,
    pub node_id: String, //EndpointId,
}

// Mirror for traffic.json
#[derive(Debug, Deserialize)]
pub struct EsaTraffic {
    pub info: String,
    pub src: String, //EndpointId,
    pub dst: String, //EndpointId,
    pub start_time: u64,
    pub end_time: i64,
    pub adu_size: usize,
    pub interval: u64,
    pub ttl: u64,
}

// Mirror for *_contacts.csv
#[derive(Debug, Deserialize)]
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

// Mirror for visibility.csv
#[derive(Debug, Deserialize)]
pub struct EsaVisibility {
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

    #[serde(rename = "link_type # Simulation starting time: 2026-01-01T00:00:00 UTC")]
    pub link_type: String,
}

pub mod csv;
pub mod json;

pub fn parse_files(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    csv::parse_csv_files(0)?;
    println!(".csv files parsing complete!");
    let (esa_node, esa_traffic) = json::parse_json_files(path).unwrap();
    println!("Node: {:?}", esa_node);
    println!("Traffic: {:?}", esa_traffic);
    Ok(())
}

pub fn parse_args() -> Result<PathBuf, String> {
    let args: Vec<String> = env::args().collect();
    let package_path = env!("CARGO_MANIFEST_DIR");
    let mut path: PathBuf;

    path = PathBuf::from(package_path);
    if args.len() == 1 {
        path.push("scenarios/");
    } else if args.len() == 2 {
        path.push(&args[1]);
    } else {
        return Err(String::from("too many args"));
    }
    return Ok(path);
}
