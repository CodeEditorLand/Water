//! # Parity::Parity::Differential::Contract::Call: Call
//!
//! ## Contract
//!
//! - Leaf `Call` of `Parity::Parity::Differential::Contract`; the parent router
//!   contract applies.

/// One recorded call reduced for differential replay.
pub(in crate::Parity::Comparison::Differential) struct Struct {

	pub(in crate::Parity::Comparison::Differential) Surface:String,

	pub(in crate::Parity::Comparison::Differential) Args:String,

	pub(in crate::Parity::Comparison::Differential) Result:String,

	pub(in crate::Parity::Comparison::Differential) Error:bool,

	pub(in crate::Parity::Comparison::Differential) Flow:String,

	pub(in crate::Parity::Comparison::Differential) Stack:Vec<String>,

	pub(in crate::Parity::Comparison::Differential) PID:u64,
}
