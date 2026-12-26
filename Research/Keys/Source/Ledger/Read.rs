//! # ResearchKeys::Ledger::Read: Read
//!
//! ## Contract
//!
//! - Leaf `Read` of `ResearchKeys::Ledger`; the parent router contract applies.

/// Reads one ledger from `<WaterDir>/<Relative>`.
///
/// # Errors
///
/// Returns `Ledger_Missing` when the file is absent or unreadable and
/// `Ledger_Malformed` when the JSON does not parse.
pub fn Fn(WaterDir:&Path, Relative:&str) -> Result<Value, String> {

	let Path = WaterDir.join(Relative);

	if !Path.is_file() {
		return Err(format!("Ledger_Missing: {}", Path.display()));
	}

	Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Ledger_Malformed: {}: {Error}", Path.display())
	})
}

use std::path::Path;

use serde_json::Value;
