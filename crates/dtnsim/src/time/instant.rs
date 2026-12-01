use super::real_time::RealTime;
use super::sim_time::SimTime;

#[derive(Debug)]
pub struct Time {
    pub sim_time: SimTime,
    /// Kept for display and debugging; the engine only advances on `sim_time`.
    #[allow(dead_code)]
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
