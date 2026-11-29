pub mod real_time;
pub mod sim_time;
pub mod time;

pub use sim_time::SimTime;
pub use time::Time;

pub use bpv7::time::DTN_EPOCH_OFFSET_MS;

pub fn duration_ms(seconds: f64) -> u64 {
    (seconds * 1000.0).round() as u64
}
