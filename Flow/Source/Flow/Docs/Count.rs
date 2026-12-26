//! # Flow::Flow::Docs::Count: count an array or number field
//!
//! ## Contract
//!
//! - `Fn(Value:&Value, Name:&str) -> usize`: counts an array or number field,
//!   defaulting to zero.
//!
//! ## Limits
//!
//! - Non-array, non-number or absent fields yield zero.

/// Counts an array or number field, defaulting to zero.
pub(super) fn Fn(Value:&Value, Name:&str) -> usize {

	match Value.get(Name) {
		Some(Value::Array(Items)) => Items.len(),

		Some(Value::Number(Number)) => Number.as_u64().unwrap_or(0) as usize,

		_ => 0,
	}
}

use serde_json::Value;
