//! # Events::Record::Row::From_JSON: JSON string to row
//!
//! ## Contract
//!
//! - `Struct::From_JSON(Text:&str) -> Result<Self, String>`: parses one JSON
//!   object string and reads it through `Struct::From_Value`.
//! - Refuses when the text is not JSON (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Returns the `serde_json` parse error text when `Text` is not JSON, or
//!   `Row_Port_Missing` from `From_Value`.

impl Struct {

	/// Parses a row from one JSON object string.
	///
	/// # Errors
	///
	/// Returns the `serde_json` parse error text when `Text` is not JSON, or
	/// `Row_Port_Missing` from `From_Value`.
	pub fn From_JSON(Text:&str) -> Result<Self, String> {
		let Value:serde_json::Value =
			serde_json::from_str(Text).map_err(|Error| Error.to_string())?;

		Self::From_Value(&Value)
	}
}

use super::Struct;
