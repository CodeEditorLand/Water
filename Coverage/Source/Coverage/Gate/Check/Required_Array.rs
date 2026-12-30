//! # Coverage::Coverage::Gate::Check::Required_Array: required ledger array
//!
//! ## Contract
//!
//! - `Fn(Value, Pointer, Path) -> Result<&Vec<Value>, String>`: reads one
//!   required JSON array field from the written coverage ledger; refuses a
//!   missing or non-array field as `Coverage_Invalid: <path>: <pointer> is
//!   missing or not an array`.
//!
//! ## Limits
//!
//! - Reads only; does not coerce another JSON type into an array.

/// Reads one required JSON array field from the written coverage ledger.
pub(super) fn Fn<'A>(
	Value:&'A Value,

	Pointer:&str,

	Path:&Path,
) -> Result<&'A Vec<Value>, String> {

	Value.pointer(Pointer).and_then(Value::as_array).ok_or_else(|| {
		format!(
			"Coverage_Invalid: {}: `{Pointer}` is missing or not an array",

			Path.display()
		)
	})
}

use std::path::Path;

use serde_json::Value;
