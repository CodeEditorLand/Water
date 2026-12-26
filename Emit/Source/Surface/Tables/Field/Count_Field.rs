//! # Emit::Tables::Field::Count_Field: Reads an optional non-negative integer field
//!
//! ## Contract
//!
//! - Leaf `Field::Count_Field` of `Emit::Tables`; the parent router contract
//!   applies.

/// Reads an optional non-negative integer field.
pub(crate) fn Fn(
	Value:&Value,

	Name:&str,

	Prefix:&str,
) -> Result<Option<usize>, String> {

	match Value.get(Name) {
		None => Ok(None),

		Some(Item) => {
			Item.as_u64()
				.map(|Count| Some(Count as usize))
				.ok_or_else(|| format!("{}:{}", Prefix, Name))
		},
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use Syntactic::TypeScript::Machine;
