use crate::block::FragmentInfo;
use crate::bundle::BundleControlFlags;
use crate::crc_type::CrcType;
use crate::eid::Eid;
use crate::time::BpTimestamp;

#[derive(Debug)]
pub struct PrimaryBlock {
    pub version: u8,
    pub bundle_control_flags: BundleControlFlags,
    pub crc_type: CrcType,
    pub destination_eid: Eid,
    pub source_eid: Eid,
    pub report_to_eid: Eid,
    pub creation_timestamp: BpTimestamp,
    pub lifetime: u64, //SimTime,
    pub fragment_info: FragmentInfo,
    pub crc_value: Option<Vec<u8>>,
}

impl PrimaryBlock {
    pub fn new() -> Self {
        Self {
            version: 7,
            bundle_control_flags: BundleControlFlags::new(),
            crc_type: CrcType::None,
            destination_eid: Eid::None,
            source_eid: Eid::None,
            report_to_eid: Eid::None,
            creation_timestamp: BpTimestamp::new(),
            lifetime: 0,
            fragment_info: FragmentInfo::NotFragment,
            crc_value: Some(Vec::new()),
        }
    }
}
