use super::time::Time;
use std::path::PathBuf;

pub struct SimEvent {
    time: Time,
    event: String,
}

pub struct SimEngine {
    start_time: Time,
    end_time: Time,
    events: Vec<SimEvent>,
    pub scenarios_path: PathBuf,
}

impl SimEngine {
    pub fn new(scenarios_path: PathBuf) -> Self {
        Self {
            start_time: Time::new(0),
            end_time: Time::new(0),
            events: Vec::new(),
            scenarios_path,
        }
    }
    pub fn scenarios_path(&self) -> &PathBuf {
        &self.scenarios_path
    }
}
