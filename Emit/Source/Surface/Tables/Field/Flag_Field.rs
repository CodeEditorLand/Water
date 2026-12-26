//! # Emit::Tables::Field::Flag_Field: Reads a required boolean field
//!
//! ## Contract
//!
//! - Leaf `Field::Flag_Field` of `Emit::Tables`; the parent router contract
//!   applies.

/// Reads a required boolean field.
pub(crate) fn Fn(Value:&Value, Name:&str, Prefix:&str) -> Result<bool, String> {

	Value
		.get(Name)
		.and_then(Value::as_bool)
		.ok_or_else(|| format!("{}:{}", Prefix, Name))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
