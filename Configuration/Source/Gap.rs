//! # LibraryWater::Gap: one gap row
//!
//! ## Contract
//!
//! - `Struct`: one `gap.json` row carrying `Port`, `Declared`, `Observed`,
//!   `Tested`, `Implemented`, and `Class` (`mechanical` or `semantic`).
//! - Refuses nothing at this level: the diff decides which rows exist
//!   (mechanism: declaration only).
//!
//! ## Limits
//!
//! - Does not validate `Class` values or enforce consistency among the four
//!   flags.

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
