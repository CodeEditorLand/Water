//! # Parity::Parity::Differential::Case: Case
//!
//! ## Contract
//!
//! - Leaf `Case` of `Parity::Parity::Differential`; the parent router contract
//!   applies.

/// One deterministic sampled differential case reduced for receipt evidence.
pub(in crate::Parity::Comparison::Differential) struct Struct {

	pub(in crate::Parity::Comparison::Differential) Seed:u64,

	pub(in crate::Parity::Comparison::Differential) Surface:String,

	pub(in crate::Parity::Comparison::Differential) ArgsDigest:String,

	pub(in crate::Parity::Comparison::Differential) UpstreamDigest:String,

	pub(in crate::Parity::Comparison::Differential) TileDigest:String,

	pub(in crate::Parity::Comparison::Differential) Kinds:Vec<String>,

	pub(in crate::Parity::Comparison::Differential) Match:bool,

	pub(in crate::Parity::Comparison::Differential) Digest:String,
}

#[path = "Case/New.rs"]
pub mod New;

#[path = "Case/Value.rs"]
pub mod Value;
