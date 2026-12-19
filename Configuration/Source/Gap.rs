//! # Water::Gap: one gap row
//!
//! ## What this is
//!
//! One row of `gap.json`: port plus declared / observed / tested /
//! implemented flags and the class (`mechanical` or `semantic`).
//!
//! ## What it refuses
//!
//! - Nothing: the diff decides which rows exist.

/// One gap row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Declared by the dictionary.
	pub Declared:bool,

	/// Observed by the loop.
	pub Observed:bool,

	/// Exercised by a test.
	pub Tested:bool,

	/// Implemented (Native).
	pub Implemented:bool,

	/// `mechanical` or `semantic`.
	pub Class:String,
}
