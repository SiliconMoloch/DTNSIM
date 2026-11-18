pub mod real_time;
pub mod sim_time;
pub mod time;

pub use sim_time::SimTime;
pub use time::Time;

pub use bpv7::time::DTN_EPOCH_OFFSET_MS;
