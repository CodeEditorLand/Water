//! # Water::Profile: measured in/out per port
//!
//! ## What this is
//!
//! The profiler row: in/out calls and bytes, latency p50/p95, error count and
//! digest. `Profile::Fold` aggregates events into rows.
//!
//! ## What it refuses
//!
//! - Nothing: a port with no events has no row.

pub mod Fold;

/// Measured behaviour per port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Calls in.
	pub InCalls:u64,

	/// Bytes in.
	pub InBytes:u64,

	/// Calls out.
	pub OutCalls:u64,

	/// Bytes out.
	pub OutBytes:u64,

	/// Latency p50 in milliseconds.
	pub LatencyP50:u64,

	/// Latency p95 in milliseconds.
	pub LatencyP95:u64,

	/// Error count.
	pub Errors:u64,

	/// sha256 seal of the profile row.
	pub Digest:String,
}
