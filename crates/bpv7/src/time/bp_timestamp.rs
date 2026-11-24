//use super::time::Time;

#[derive(Debug)]
pub struct BpTimestamp {
    bundle_creation_time: u64, //Time,
    sequence_number: u64,
}

impl BpTimestamp {
    pub fn new() -> Self {
        Self {
            bundle_creation_time: 0, //Time::new(0),
            sequence_number: 0,
        }
    }
}
