use crate::block::FragmentInfo;
use crate::bundle::BundleControlFlags;
use crate::crc::Crc;
use crate::eid::Eid;
use crate::time::BpTimestamp;

#[derive(Debug)]
pub struct PrimaryBlock {
    pub version: u8,
    pub bundle_control_flags: BundleControlFlags,
    pub crc: Crc,
    pub destination_eid: Eid,
    pub source_eid: Eid,
    pub report_to_eid: Eid,
    pub creation_timestamp: BpTimestamp,
    pub lifetime: u64, //SimTime,
    pub fragment_info: FragmentInfo,
}

impl PrimaryBlock {
    pub fn new(creation_time: u64, sequence_number: u64) -> Self {
        Self {
            version: 7,
            bundle_control_flags: BundleControlFlags::new(),
            crc: Crc::None,
            destination_eid: Eid::None,
            source_eid: Eid::None,
            report_to_eid: Eid::None,
            creation_timestamp: BpTimestamp::new(creation_time, sequence_number),
            lifetime: 0,
            fragment_info: FragmentInfo::NotFragment,
        }
    }
}
