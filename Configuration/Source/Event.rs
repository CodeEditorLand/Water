//! # Water::Event: one observed call
//!
//! ## What this is
//!
//! The raw observation a surveyor records: port, argument bytes, result
//! bytes, duration and error flag. `Profile::Fold` aggregates events per port.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the port id is matched against the Fabric by the
//!   diff step; an unknown port becomes `Unclaimed` in the gap.

/// One observed call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Size of the arguments in bytes.
	pub ArgsBytes:usize,

	/// Size of the result in bytes.
	pub ResultBytes:usize,

	/// Duration in milliseconds.
	pub DurationMS:u64,

	/// Whether the call returned an error.
	pub Error:bool,

	/// Flow id (correlation across a strand).
	pub Flow:String,

	/// Call stack at the time of the call (port ids, outermost first);
	/// a port present in its own stack is a re-entry and clones its tile.
	pub Stack:Vec<String>,
}
