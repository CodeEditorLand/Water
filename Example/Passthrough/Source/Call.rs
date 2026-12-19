//! # ExamplePassthrough::Call: the one single struct
//!
//! ## What this is
//!
//! Port, input value, the passed-through result and the mocked result.
//!
//! ## What it refuses
//!
//! - Nothing: a plain struct.

/// The one struct the example carries through.
pub struct Struct {
	/// Port id.
	pub Port:String,

	/// Input value.
	pub Value:String,

	/// Result of the real upstream (recorded and passed through).
	pub Passed:String,

	/// Result of the mock upstream (the generic Passthrough as mock).
	pub Mocked:String,
}
