//! # Emit::Cocoon::Protocol::Text_Field: Reads a required non-empty string field
//!
//! ## Contract
//!
//! - Leaf `Protocol::Text_Field` of `Emit::Cocoon`; the parent router contract
//!   applies.

/// Reads a required non-empty string field.
pub(crate) fn Fn(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<String, String> {

	Value
		.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.map(str::to_string)
		.ok_or_else(|| format!("{}_Invalid:{}", Prefix, Name))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;
