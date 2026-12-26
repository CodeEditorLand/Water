//! # ResearchKeys::Ledger::Object: Object
//!
//! ## Contract
//!
//! - Leaf `Object` of `ResearchKeys::Ledger`; the parent router contract
//!   applies.

/// Requires a JSON object field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not an object.
pub fn Fn<'a>(
	Doc:&'a Value,

	Key:&str,

	Label:&str,
) -> Result<&'a Map<String, Value>, String> {

	Doc.get(Key).and_then(Value::as_object).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be an object")
	})
}

use serde_json::{Map, Value};
