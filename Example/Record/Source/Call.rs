//! # LibraryExampleRecord::Call: the call the example observes
//!
//! ## Contract
//!
//! - `Struct` holds the single field `Value`, the value carried by the call.
//! - Refuses nothing: plain data record (mechanism: no `Result`).
//!
//! ## Limits
//!
//! - Carries no methods; `Run::Fn` reads only `Value.len()` for the recorded
//!   byte sizes.

/// The one struct the example observes.
pub struct Struct {

	/// The value carried by the call.
	pub Value:String,
}
