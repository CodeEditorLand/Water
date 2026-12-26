//! # LibraryWater::Profile: measured in/out per port
//!
//! ## Contract
//!
//! - `Struct`: measured behaviour for one port: `Port`, `InCalls`, `InBytes`,
//!   `OutCalls`, `OutBytes`, `LatencyP50`, `LatencyP95`, `Errors` and sha256
//!   `Digest`.
//! - `Profile::Fold::Fn` aggregates events into one row per observed port.
//! - Refuses nothing at this level: plain data struct (mechanism: type); a port
//!   with no events has no row.
//!
//! ## Limits
//!
//! - Does not validate fields, compute percentiles, or verify `Digest`;
//!   `Profile::Fold` owns aggregation.

/// Aggregates events into profile rows.
#[path = "Profile/Fold.rs"]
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
