//! # Parity::Parity::Oracle::Execution::Execution_Count: Execution Count
//!
//! ## Contract
//!
//! - Leaf `Execution_Count` of `Parity::Parity::Oracle::Execution`; the parent
//!   router contract applies.

/// Reads a numeric field from an execution summary.
pub(in crate::Parity::Comparison::Oracle) fn Fn(
	Execution:&Value,

	Name:&str,
) -> u64 {

	Execution.get(Name).and_then(Value::as_u64).unwrap_or(0)
}

use serde_json::Value;
