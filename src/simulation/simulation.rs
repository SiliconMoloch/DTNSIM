use super::time::{RealTime, SimTime, Time};

pub struct SimEvent {
    time: Time,
    event: String,
}

pub struct SimEngine {
    end_time: Time,
    events: Vec<SimEvent>,
}

impl SimEngine {
    fn new(end_time: SimTime) -> Self {
        Self {
            end_time: Time {
                sim_time: end_time,
                real_time: RealTime::from_sim_time(&end_time),
            },
            events: Vec::new(),
        }
    }
}
