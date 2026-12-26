//! # ResearchKeys::Ledger::Array: Array
//!
//! ## Contract
//!
//! - Leaf `Array` of `ResearchKeys::Ledger`; the parent router contract
//!   applies.

/// Requires a JSON array field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not an array.
pub fn Fn<'a>(
	Doc:&'a Value,

	Key:&str,

	Label:&str,
) -> Result<&'a Vec<Value>, String> {

	Doc.get(Key).and_then(Value::as_array).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be an array")
	})
}

use serde_json::Value;
