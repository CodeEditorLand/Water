//! # Parity::Parity::Oracle::Execution::Required_Count: Required Count
//!
//! ## Contract
//!
//! - Leaf `Required_Count` of `Parity::Parity::Oracle::Execution`; the parent
//!   router contract applies.

/// Reads a required unsigned numeric field from an execution receipt.
pub(super) fn Fn(Value:&Value, Name:&str, Path:&Path) -> Result<u64, String> {

	Value
		.get(Name)
		.and_then(Value::as_u64)
		.ok_or_else(|| format!("{}: missing number {Name}", Path.display()))
}

use std::path::Path;

use serde_json::Value;
