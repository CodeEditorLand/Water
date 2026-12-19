//! # Events::Row: one observed call
//!
//! ## What this is
//!
//! The row the probe records: port, byte sizes, duration, error flag, flow,
//! call stack and pid.
//!
//! ## What it refuses
//!
//! - Nothing: a plain record.

/// One observed call.
#[derive(Clone)]
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Size of the arguments in bytes.
	pub ArgsBytes:u32,

	/// Size of the result in bytes.
	pub ResultBytes:u32,

	/// Duration in milliseconds.
	pub DurationMS:u32,

	/// Whether the call failed.
	pub Error:bool,

	/// Flow id.
	pub Flow:String,

	/// Caller stack (port ids, outermost first).
	pub Stack:Vec<String>,

	/// Process id.
	pub Pid:u32,
}
