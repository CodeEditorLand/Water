//! # LibraryExamplePassthrough::Call: the call the example carries
//!
//! ## Contract
//!
//! - `Struct` holds one call: `Port`, the input `Value`, the real upstream
//!   result `Passed` and the mock upstream result `Mocked`.
//! - Refuses nothing: plain data record (mechanism: no `Result`).
//!
//! ## Limits
//!
//! - Carries no methods and no validation; the values are whatever `Pass::Fn`
//!   returned.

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
