//! # WaterParity::Parity::Record: one recorded call reduced for parity
//!
//! ## What this is
//!
//! The fields the parity proxy compares for one observed call row.
//!
//! ## What it refuses
//!
//! - Nothing: a plain record.

/// One recorded call record reduced to the fields the parity proxy compares.
pub struct Struct {
	pub ArgsBytes:u64,

	pub ResultBytes:u64,

	pub Error:bool,

	pub Flow:String,
}
