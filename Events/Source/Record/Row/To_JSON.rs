//! # Events::Record::Row::To_JSON: row to one JSON object string
//!
//! ## Contract
//!
//! - `Struct::To_JSON(&self) -> String`: one JSON object string, `{}` when the
//!   serializer fails.
//!
//! ## Limits
//!
//! - Delegates the wire shape to `Struct::To_Value`.

impl Struct {

	/// Serializes the row as one JSON object string; `{}` if serialization
	/// fails.
	pub fn To_JSON(&self) -> String {
		serde_json::to_string(&self.To_Value()).unwrap_or_else(|_| "{}".into())
	}
}

use super::Struct;
