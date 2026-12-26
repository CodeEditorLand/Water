//! # Parity::Parity::Oracle::Execution::Required_Text: Required Text
//!
//! ## Contract
//!
//! - Leaf `Required_Text` of `Parity::Parity::Oracle::Execution`; the parent
//!   router contract applies.

/// Reads a required non-empty string field from an execution receipt.
pub(super) fn Fn(
	Value:&Value,

	Name:&str,

	Path:&Path,
) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{}: missing string {Name}", Path.display()))
}

use std::path::Path;

use serde_json::Value;
