//! # Emit::Gate::Row_Text: required ledger row text field
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> Result<&str, String>`: reads one required non-empty
//!   string field from a ledger row, refusing a missing or blank field as
//!   `RouteState_Invalid:<Name>`.
//!
//! ## Limits
//!
//! - Requires a non-empty trimmed string; other types refuse.

/// Reads one required non-empty string field from a ledger row.
pub(super) fn Fn<'A>(Row:&'A Value, Name:&str) -> Result<&'A str, String> {

	Row.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.ok_or_else(|| format!("RouteState_Invalid:{}", Name))
}

use serde_json::Value;
