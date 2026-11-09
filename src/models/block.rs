use crate::models::types::{SimTime};
use crate::models::eid::EndpointId;

#[derive(Debug)]
pub struct PrimaryBlock {
    pub source_id:      EndpointId,
    pub destination_id: EndpointId,
    pub lifetime:       SimTime,
    pub creation_time:  SimTime,
}

#[derive(Debug)]
pub enum ExtensionBlock {
    Bib { target: u8, signature: Vec<u8> },
    Bcb { target: u8, encrypted_key: Vec<u8> },
}

pub type    PayloadBlock = Vec<u8>;
