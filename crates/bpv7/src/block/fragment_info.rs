#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentInfo {
    NotFragment,
    Fragment { offset: u64, total_adu_length: u64 },
}

impl FragmentInfo {
    pub fn is_fragment(&self) -> bool {
        matches!(self, Self::Fragment { .. })
    }

    pub fn offset(&self) -> Option<u64> {
        match self {
            Self::Fragment { offset, .. } => Some(*offset),
            Self::NotFragment => None,
        }
    }

    pub fn total_adu_length(&self) -> Option<u64> {
        match self {
            Self::Fragment {
                total_adu_length, ..
            } => Some(*total_adu_length),
            Self::NotFragment => None,
        }
    }
}
