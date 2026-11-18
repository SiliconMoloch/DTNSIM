use super::DTN_EPOCH_OFFSET_MS;
use super::sim_time::SimTime;
use chrono::DateTime;

#[derive(Debug)]
pub struct RealTime {
    pub value: String,
}

impl RealTime {
    pub fn new(value: String) -> Self {
        Self { value }
    }

    pub fn from_sim_time(sim_time: &SimTime) -> Self {
        if sim_time.value == 0 {
            return Self::new("Unknown".to_string());
        }
        let unix_ms = DTN_EPOCH_OFFSET_MS + sim_time.value as i64 - 1;
        let dt = DateTime::from_timestamp_millis(unix_ms).expect("invalid ts");
        Self::new(dt.format("%Y-%m-%dT%H:%M:%S UTC").to_string())
    }
}
