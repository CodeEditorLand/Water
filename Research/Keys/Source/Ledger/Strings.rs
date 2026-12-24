//! # ResearchKeys::Ledger::Strings: Strings
//!
//! ## Contract
//!
//! - Leaf `Strings` of `ResearchKeys::Ledger`; the parent router contract applies.

use serde_json::Value;

use super::Array;

/// Requires a string array field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent, not an array, or contains
/// a non-string item.
pub fn Fn(
	Doc:&Value,

	Key:&str,

	Label:&str,
) -> Result<Vec<String>, String> {
	let Items = Array::Fn(Doc, Key, Label)?;

	let mut Out = Vec::with_capacity(Items.len());

	for Item in Items {
		Out.push(
			Item.as_str()
				.ok_or_else(|| {
					format!(
						"Ledger_Malformed: {Label}: `{Key}` must contain strings"
					)
				})?
				.to_owned(),
		);
	}

	Ok(Out)
}
