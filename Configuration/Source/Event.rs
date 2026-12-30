//! # LibraryWater::Event: one observed call
//!
//! ## Contract
//!
//! - `Struct`: one observed call carrying `Port`, `ArgsBytes`, `ResultBytes`,
//!   `DurationMS`, `Error`, `Flow`, and `Stack`.
//! - Refuses nothing at this level: port matching against the Fabric happens in
//!   the diff step, where an unknown port becomes `Unclaimed` (mechanism:
//!   consumer `match`).
//!
//! ## Limits
//!
//! - Does not validate `Port` against the Fabric or enforce that `Stack` is
//!   outermost-first; it only stores the observation.
//! - Does not interpret `Flow` or `Error`.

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
