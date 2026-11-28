#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BpTimestamp {
    creation_time: u64,
    sequence_number: u64,
}

impl BpTimestamp {
    pub fn new(creation_time: u64, sequence_number: u64) -> Self {
        Self {
            creation_time,
            sequence_number,
        }
    }

    pub fn creation_time(&self) -> u64 {
        self.creation_time
    }

    pub fn sequence_number(&self) -> u64 {
        self.sequence_number
    }
}
