#[derive(PartialEq, Debug, Clone)]
pub struct Ssp {
    ssp: String,
    demux: String,
}

impl Ssp {
    pub fn valid_ssp(_ssp: &String) -> bool {
        true
    }
    pub fn new(ssp: String) -> Option<Self> {
        if Self::valid_ssp(&ssp) {
            let rest = ssp.strip_prefix("//")?;
            let (_node, demux) = rest.split_once('/')?;
            let demux = demux.to_string();

            Some(Self { ssp, demux })
        } else {
            None
        }
    }

    pub fn ssp(&self) -> &str {
        &self.ssp
    }
}

#[derive(PartialEq, Debug, Clone)]
pub enum Eid {
    Dtn(Ssp),
    Ipn { node: u64, service: u64 },
    None,
    Unknown { scheme: u64, ssp: Vec<u8> },
}

impl Eid {
    pub fn is_null(&self) -> bool {
        matches!(self, Eid::None)
    }
    pub fn is_singleton(&self) -> Option<bool> {
        match self {
            Eid::Dtn(ssp) => Some(!ssp.demux.starts_with('~')),
            Eid::Ipn { .. } => Some(true),
            Eid::None => Some(false),
            Eid::Unknown { .. } => None,
        }
    }
}
