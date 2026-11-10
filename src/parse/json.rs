use crate::parse::{EsaNode, EsaTraffic};
use serde::Deserialize;
use std::fs::File;
use std::path::PathBuf;

pub fn parse_json_files(
    path: PathBuf,
) -> Result<(Vec<EsaNode>, Vec<EsaTraffic>), Box<dyn std::error::Error>> {
    let traffic_path = path.join("traffic.json");
    let node_path = path.join("nodes.json");
    println!("{} {}", traffic_path.display(), node_path.display());
    let traffic_file = File::open(traffic_path)?;
    let node_file = File::open(node_path)?;
    let esa_node: Vec<EsaNode> = serde_json::from_reader(node_file)?;
    let esa_traffic: Vec<EsaTraffic> = serde_json::from_reader(traffic_file)?;

    Ok((esa_node, esa_traffic))
}
