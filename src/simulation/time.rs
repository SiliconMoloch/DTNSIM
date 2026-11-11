use chrono::DateTime;

#[derive(Clone, Copy, Debug)]
pub struct SimTime {
    value: u64, // seconds
}

impl SimTime {
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    pub fn from_real_time(real_time: &RealTime) -> Result<Self, chrono::ParseError> {
        let dt = DateTime::parse_from_rfc3339(real_time.value.as_str())?;
        Ok(Self::new(dt.timestamp() as u64))
    }
}

#[derive(Debug)]
pub struct RealTime {
    value: String,
}

impl RealTime {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn from_sim_time(sim_time: &SimTime) -> Self {
        let dt = DateTime::from_timestamp(sim_time.value as i64, 0).expect("Invalid timestamp");

        Self::new(dt.format("%Y-%m-%dT%H:%M:%S UTC").to_string())
    }
}

#[derive(Debug)]
pub struct Time {
    pub sim_time: SimTime,
    pub real_time: RealTime,
}

impl Time {
    pub fn new(sim_time: u64) -> Self {
        let sim_time = SimTime::new(sim_time);
        let real_time = RealTime::from_sim_time(&sim_time);

        Self {
            sim_time,
            real_time,
        }
    }

    pub fn from_real_time(real_time: String) -> Result<Self, chrono::ParseError> {
        let real_time = RealTime::new(real_time);
        let sim_time = SimTime::from_real_time(&real_time)?;

        Ok(Self {
            sim_time,
            real_time,
        })
    }
}
