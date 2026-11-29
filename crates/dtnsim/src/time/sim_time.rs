use super::DTN_EPOCH_OFFSET_MS;
use super::real_time::RealTime;
use crate::simulation::SimEngine;
use chrono::DateTime;

#[derive(Clone, Copy, Debug)]
pub struct SimTime {
    pub value: u64, // milliseconds since Sat Jan 01 2000 00:00:00.000
}

impl SimTime {
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    pub fn from_real_time(real_time: &RealTime) -> Result<Self, chrono::ParseError> {
        let dt = DateTime::parse_from_rfc3339(real_time.value.as_str())?;
        let unix_ms = dt.timestamp_millis();
        let dtn_ms = unix_ms - DTN_EPOCH_OFFSET_MS + 1;
        if dtn_ms <= 0 {
            return Ok(Self::new(0));
        }
        Ok(Self::new(dtn_ms as u64))
    }
}

impl SimEngine {
    pub fn abs_time(&self, seconds: f64) -> SimTime {
        SimTime::new(self.start_time.sim_time.value + (seconds * 1000.0).round() as u64)
    }
}
