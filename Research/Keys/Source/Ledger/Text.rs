//! # ResearchKeys::Ledger::Text: Text
//!
//! ## Contract
//!
//! - Leaf `Text` of `ResearchKeys::Ledger`; the parent router contract applies.

/// Requires a string field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not a string.
pub fn Fn(Doc:&Value, Key:&str, Label:&str) -> Result<String, String> {

	Doc.get(Key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be a string")
	})
}

use serde_json::Value;
