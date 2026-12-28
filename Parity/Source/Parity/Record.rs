//! # Parity::Parity::Record: one recorded call reduced for parity
//!
//! ## Contract
//!
//! - `Struct`: the fields the parity proxy compares for one observed call row -
//!   `ArgsBytes`, `ResultBytes`, `Error`, `Flow` and the bounded
//!   `Args`/`Result` text samples replayed against the contract handlers.
//!
//! ## Limits
//!
//! - A plain record; it does not validate or derive its fields.

/// One recorded call record reduced to the fields the parity proxy compares.
pub struct Struct {

	/// Byte size of the serialised call arguments.
	pub ArgsBytes:u64,

	/// Byte size of the serialised call result.
	pub ResultBytes:u64,

	/// Whether the recorded call returned an error.
	pub Error:bool,

	/// The flow name the call was recorded under.
	pub Flow:String,

	/// Bounded JSON text sample of the arguments (empty when not sampled).
	pub Args:String,

	/// Bounded JSON text sample of the result (empty when not sampled).
	pub Result:String,
}
