//! # Events::Record::Serialize: rows to JSON array text
//!
//! ## Contract
//!
//! - `Fn(Rows:&[crate::Record::Row::Struct]) -> Result<String, String>`: maps
//!   each row through `Row::Struct::To_Value` and serializes the array as JSON
//!   text with the wire keys `Port`, `ArgsBytes`, `ResultBytes`, `DurationMS`,
//!   `Error`, `Flow`, `Stack`, `PID`.
//! - `MUST NOT` reorder or alter rows: the array follows the slice order
//!   (mechanism: `iter().map().collect()`).
//! - Refuses a serialization failure as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - An empty slice yields `[]`.
//! - The error path exists for `serde_json`; the rows are already `Value`s, so
//!   the current row shapes do not reach it.

/// Serializes rows to a JSON array string.
///
/// # Errors
///
/// Returns the `serde_json` error text when the array cannot be serialized.
pub fn Fn(Rows:&[crate::Record::Row::Struct]) -> Result<String, String> {

	serde_json::to_string(&{
		let Eliminated:Vec<serde_json::Value> =
			Rows.iter().map(|Row| Row.To_Value()).collect();

		Eliminated
	})
	.map_err(|Error| Error.to_string())
}
