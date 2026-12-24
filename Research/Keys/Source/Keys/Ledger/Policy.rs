//! # ResearchKeys::Keys::Ledger::Policy: Policy
//!
//! ## Contract
//!
//! - Leaf `Policy` of `ResearchKeys::Keys::Ledger`; the parent router contract applies.

/// Reads Policy.json surface rows.
pub(in crate::Keys) fn Fn(
	WaterDir:&Path,
	Rows:&mut BTreeSet<Row>,
) -> Result<(), String> {
	const LABEL:&str = "Target/Policy.json";

	let Doc = Ledger::Read::Fn(WaterDir, "Policy.json")?;

	let Surfaces = Ledger::Array::Fn(&Doc, "surfaces", LABEL)?;

	for (Index, Item) in Surfaces.iter().enumerate() {
		let Label = format!("{LABEL}: surfaces[{Index}]");

		let Surface = Ledger::Text::Fn(Item, "Surface", &Label)?;

		if Surface.is_empty() {
			return Err(format!(
				"Ledger_Malformed: {Label}: `Surface` is empty"
			));
		}

		Rows.insert(Row_Of::Fn(
			"Policy/Surface",
			&Surface,
			"Target/Policy.json#surfaces",
			"",
			"",
			"",
		));
	}

	Ok(())
}

use std::collections::BTreeSet;
use std::path::Path;

use crate::Keys::Row::Row_Of;
use crate::Ledger;
use crate::Row::Row;
