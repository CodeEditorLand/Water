//! # Emit::Tables::Field::Text_Field: Reads a required string field
//!
//! ## Contract
//!
//! - Leaf `Field::Text_Field` of `Emit::Tables`; the parent router contract
//!   applies.

/// Reads a required string field.
pub(crate) fn Fn(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| format!("{}:{}", Prefix, Name))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
