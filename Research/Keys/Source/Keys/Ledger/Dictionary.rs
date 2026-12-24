//! # ResearchKeys::Keys::Ledger::Dictionary: Dictionary
//!
//! ## Contract
//!
//! - Leaf `Dictionary` of `ResearchKeys::Keys::Ledger`; the parent router contract applies.

use std::collections::BTreeSet;
use std::path::Path;

use crate::Keys::Row::Row_Of;
use crate::Ledger;
use crate::Row::Row;

/// Reads Dictionary.json exact surfaces.
pub(in crate::Keys) fn Fn(
	WaterDir:&Path,
	Rows:&mut BTreeSet<Row>,
) -> Result<(), String> {
	const LABEL:&str = "Target/Dictionary.json";

	let Doc = Ledger::Read::Fn(WaterDir, "Dictionary.json")?;

	let Surfaces = Ledger::Strings::Fn(&Doc, "surfaces", LABEL)?;

	if Surfaces.is_empty() {
		return Err(format!("Ledger_Malformed: {LABEL}: `surfaces` is empty"));
	}

	for Surface in Surfaces {
		if Surface.is_empty() {
			return Err(format!(
				"Ledger_Malformed: {LABEL}: `surfaces` contains an empty name"
			));
		}

		Rows.insert(Row_Of::Fn(
			"Dictionary/Surface",
			&Surface,
			"Target/Dictionary.json#surfaces",
			"",
			"",
			"",
		));
	}

	Ok(())
}
