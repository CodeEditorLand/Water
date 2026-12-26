//! # Events::Ledger::Durable::Meta::From_Value: wire object to metadata
//!
//! ## Contract
//!
//! - `Struct::From_Value(Value) -> Result<Self, String>`: parses session
//!   metadata from its wire object.
//! - Refuses when `revision` or `parser` is missing
//!   (`Session_Revision_Missing`, `Session_Parser_Missing`) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `path` defaults to empty when absent.

impl Struct {

	/// Parses session metadata from its wire object.
	pub fn From_Value(Value:&serde_json::Value) -> Result<Self, String> {
		let Revision = Value
			.get("revision")
			.and_then(|Item| Item.as_str())
			.ok_or_else(|| "Session_Revision_Missing".to_string())?
			.to_string();

		let Path = Value
			.get("path")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			.to_string();

		Ok(Self {
			Parser:Value
				.get("parser")
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| "Session_Parser_Missing".to_string())?
				.to_string(),
			Path,
			Revision,
		})
	}
}

use super::Struct;
