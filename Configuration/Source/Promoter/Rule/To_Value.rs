//! # LibraryWater::Promoter::Rule::To_Value: rule as wire object
//!
//! ## Contract
//!
//! - `Struct::To_Value(&self) -> serde_json::Value`: the wire object with
//!   lowercase keys `match`, `class`, `template` and `parity`.
//! - Refuses nothing at this level: plain data row (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate `Class`, `Template`, or `Parity` values or pattern
//!   syntax.

impl Struct {

	/// The wire object for this rule (the shape `Promoter.json` stores).
	pub fn To_Value(&self) -> serde_json::Value {
		serde_json::json!({
			"class": self.Class,
			"match": self.Match,
			"parity": self.Parity,
			"template": self.Template
		})
	}
}

use super::Struct;
