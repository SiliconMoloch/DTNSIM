//! Simulation time in milliseconds since the DTN epoch.

pub mod instant;
pub mod real_time;
pub mod sim_time;

pub use instant::Time;
pub use sim_time::SimTime;

pub use bpv7::time::DTN_EPOCH_OFFSET_MS;

/// Converts scenario seconds to simulation milliseconds.
pub fn duration_ms(seconds: f64) -> u64 {
    (seconds * 1000.0).round() as u64
}
