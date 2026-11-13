mod bp_timestamp;
mod real_time;
mod sim_time;
mod time;

pub use bp_timestamp::BpTimestamp;
pub use real_time::RealTime;
pub use sim_time::SimTime;
pub use time::Time;

pub const DTN_EPOCH_OFFSET_MS: i64 = 946_684_800_000;
