//! # ResearchKeys::Ledger: strict JSON ledger readers
//!
//! ## Contract
//!
//! - `Read(<WaterDir>, <Relative>) -> Result<Value, String>`: reads an existing
//!   Water ledger through `Hosted::JSON::Read`; missing files are refused as
//!   `Ledger_Missing: <path>` and malformed JSON as `Ledger_Malformed: <path>:
//!   <error>`.
//! - `Object`, `Array`, `Strings`, `Text`, `Bool` validate one JSON field and
//!   refuse a wrong type as `Ledger_Malformed: <label>: <detail>`.
//! - `MUST` keep every refusal path-prefixed and deterministic.
//!
//! ## Limits
//!
//! - No schema inference and no parser for VS Code TypeScript; it reads only
//!   the already-derived JSON ledgers.

use std::path::Path;

use serde_json::{Map, Value};

/// Reads one ledger from `<WaterDir>/<Relative>`.
///
/// # Errors
///
/// Returns `Ledger_Missing` when the file is absent or unreadable and
/// `Ledger_Malformed` when the JSON does not parse.
pub fn Read(WaterDir:&Path, Relative:&str) -> Result<Value, String> {

	let Path = WaterDir.join(Relative);

	if !Path.is_file() {
		return Err(format!("Ledger_Missing: {}", Path.display()));
	}

	Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Ledger_Malformed: {}: {Error}", Path.display())
	})
}

/// Requires a JSON object field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not an object.
pub fn Object<'a>(
	Doc:&'a Value,

	Key:&str,

	Label:&str,
) -> Result<&'a Map<String, Value>, String> {

	Doc.get(Key).and_then(Value::as_object).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be an object")
	})
}

/// Requires a JSON array field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not an array.
pub fn Array<'a>(
	Doc:&'a Value,

	Key:&str,

	Label:&str,
) -> Result<&'a Vec<Value>, String> {

	Doc.get(Key).and_then(Value::as_array).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be an array")
	})
}

/// Requires a string array field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent, not an array, or contains
/// a non-string item.
pub fn Strings(
	Doc:&Value,

	Key:&str,

	Label:&str,
) -> Result<Vec<String>, String> {

	let Items = Array(Doc, Key, Label)?;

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

/// Requires a string field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not a string.
pub fn Text(Doc:&Value, Key:&str, Label:&str) -> Result<String, String> {

	Doc.get(Key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be a string")
	})
}

/// Requires a boolean field.
///
/// # Errors
///
/// Returns `Ledger_Malformed` when `Key` is absent or not a boolean.
pub fn Bool(Doc:&Value, Key:&str, Label:&str) -> Result<bool, String> {

	Doc.get(Key).and_then(Value::as_bool).ok_or_else(|| {
		format!("Ledger_Malformed: {Label}: `{Key}` must be a boolean")
	})
}
