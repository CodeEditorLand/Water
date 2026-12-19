//! # ExampleRecord::Call: the one single struct
//!
//! ## What this is
//!
//! One field, one observed call - the minimum the loop needs to produce a Tile.
//!
//! ## What it refuses
//!
//! - Nothing: a plain struct.

/// The one struct the example observes.
pub struct Struct {
	/// The value carried by the call.
	pub Value:String,
}
