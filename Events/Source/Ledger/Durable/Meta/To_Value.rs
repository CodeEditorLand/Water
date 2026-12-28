//! # Events::Ledger::Durable::Meta::To_Value: metadata to wire object
//!
//! ## Contract
//!
//! - `Struct::To_Value(&self) -> serde_json::Value`: wire object for session
//!   metadata with keys `parser`, `path` and `revision`.
//!
//! ## Limits
//!
//! - Emits every field verbatim.

impl Struct {

	/// Wire object for session metadata.
	pub fn To_Value(&self) -> serde_json::Value {
		serde_json::json!({
			"parser": self.Parser,
			"path": self.Path,
			"revision": self.Revision
		})
	}
}

use super::Struct;
