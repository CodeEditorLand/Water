//! # ResearchKeys::Ledger::Bool: Bool
//!
//! ## Contract
//!
//! - Leaf `Bool` of `ResearchKeys::Ledger`; the parent router contract applies.

/// Requires a boolean field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not a boolean.
pub fn Fn(Doc:&Value, Key:&str, Label:&str) -> Result<bool, String> {

	Doc.get(Key).and_then(Value::as_bool).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be a boolean")
	})
}

use serde_json::Value;
