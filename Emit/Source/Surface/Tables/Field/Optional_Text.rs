//! # Emit::Tables::Field::Optional_Text: Reads an optional string field
//!
//! ## Contract
//!
//! - Leaf `Field::Optional_Text` of `Emit::Tables`; the parent router contract
//!   applies.

/// Reads an optional string field.
pub(crate) fn Fn(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<Option<String>, String> {

	match Value.get(Name) {
		None => Ok(None),

		Some(Item) => {
			Item.as_str()
				.map(|Text| Some(Text.to_string()))
				.ok_or_else(|| format!("{}:{}", Prefix, Name))
		},
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
