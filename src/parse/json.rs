use crate::models::esa::{EsaNode, EsaPolicy, EsaTraffic};
use crate::parse::files::RawFile;
use std::error::Error;

#[derive(Debug, Clone)]
pub enum JsonData {
    Nodes(Vec<EsaNode>),
    Traffic(Vec<EsaTraffic>),
    Policy(Vec<EsaPolicy>),
}

pub fn parse_json(file: &RawFile) -> Result<JsonData, Box<dyn Error>> {
    if file
        .path
        .file_name()
        .is_some_and(|name| name == "nodes.json")
    {
        let data = serde_json::from_str(&file.content)?;
        Ok(JsonData::Nodes(data))
    } else if file
        .path
        .file_name()
        .is_some_and(|name| name == "traffic.json")
    {
        let data = serde_json::from_str(&file.content)?;
        Ok(JsonData::Traffic(data))
    } else {
        let data = serde_json::from_str(&file.content)?;
        Ok(JsonData::Policy(data))
    }
}
