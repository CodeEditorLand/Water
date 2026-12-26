//! # Parity::Parity::Oracle::Execution::Optional_Digest: Optional Digest
//!
//! ## Contract
//!
//! - Leaf `Optional_Digest` of `Parity::Parity::Oracle::Execution`; the parent
//!   router contract applies.

/// Digest of `Path` when it is a file, else `null`.
pub(in crate::Parity::Comparison::Oracle) fn Fn(
	Path:&Path,
) -> Result<Value, String> {

	if Path.is_file() {
		return Ok(json!(Hosted::Digest::File::Fn(Path)?));
	}

	Ok(Value::Null)
}

use std::path::Path;

use serde_json::{Value, json};
