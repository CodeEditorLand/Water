//! # Events::Socket::Live::Decode: decode one live line
//!
//! ## Contract
//!
//! - `Fn(Line:&str) -> Result<(u32, Meta::Struct, Row::Struct), String>`:
//!   parses one line back into its pid, metadata and row.
//! - Refuses when the line is not JSON, `pid` is missing (`Live_PID_Missing`),
//!   `row` is missing (`Live_Row_Missing`), the metadata fails
//!   `Durable::Meta::From_Value`, or the row fails
//!   `Row::Struct::From_Value` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not authenticate the sender; `pid` is whatever the line carries.

/// Decodes one live line into `(pid, meta, row)`.
///
/// # Errors
///
/// Returns `Live_PID_Missing` or `Live_Row_Missing`, the JSON parse error
/// text, or the error text of `Durable::Meta::From_Value` /
/// `Row::Struct::From_Value`.
pub fn Decode(
	Line:&str,
) -> Result<
	(
		u32,
		crate::Ledger::Durable::Meta::Struct,
		crate::Record::Row::Struct,
	),
	String,
> {
	let Value:serde_json::Value =
		serde_json::from_str(Line).map_err(|Error| Error.to_string())?;

	Ok((
		Value
			.get("pid")
			.and_then(|Item| Item.as_u64())
			.ok_or_else(|| "Live_PID_Missing".to_string())? as u32,
		crate::Ledger::Durable::Meta::Struct::From_Value(&Value)?,
		crate::Record::Row::Struct::From_Value(
			Value.get("row").ok_or_else(|| "Live_Row_Missing".to_string())?,
		)?,
	))
}
