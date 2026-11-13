mod time;
mod sim_time;
mod real_time;
mod bp_timestamp;

pub use real_time::RealTime;
pub use sim_time::SimTime;
pub use time::Time;
pub use bp_timestamp::BpTimestamp;

pub const DTN_EPOCH_OFFSET_MS: i64 = 946_684_800_000;
