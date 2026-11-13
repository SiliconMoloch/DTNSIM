use crate::models::eid::EndpointId;
use crate::models::types::SimTime;
use crate::models::bundle::BundleControlFlags;
use crate::models::time::BpTimestamp;
use crate::models::crc_type::CrcType;

#[derive(Debug)]
pub struct PrimaryBlock {
    pub version: u8,
    pub bundle_control_flags: BundleControlFlags,
    pub crc_type:   CrcType,
    pub destination_eid: EndpointId,
    pub source_eid: EndpointId,
    pub report_to_eid: EndpointId,
    pub creation_timestamp: BpTimestamp,
    pub lifetime: SimTime,
    pub fragment_offset: Option<u64>,
    pub total_adu_length: Option<u64>,
    pub crc_value: Option<Vec<u8>>,
}

impl PrimaryBlock {
    pub fn new() -> Self {
        Self {
                version: 7,
                bundle_control_flags: BundleControlFlags::new(),
                crc_type: CrcType::None,
                destination_eid: EndpointId::new(0, 0),
                source_eid: EndpointId::new(0, 0),
                report_to_eid: EndpointId::new(0, 0),
                creation_timestamp: BpTimestamp::new(),
                lifetime: 0,
                fragment_offset: Some(0),
                total_adu_length: Some(0),
                crc_value: Some(Vec::new()),
            }
        }
}
