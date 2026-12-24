//! # ResearchKeys::Keys::Ledger::Map: Map
//!
//! ## Contract
//!
//! - Leaf `Map` of `ResearchKeys::Keys::Ledger`; the parent router contract applies.

/// Reads Map/Mountain.json exact surface rows.
pub(in crate::Keys) fn Fn(
	WaterDir:&Path,
	Rows:&mut BTreeSet<Row>,
) -> Result<(), String> {
	const LABEL:&str = "Target/Map/Mountain.json";

	let Doc = Ledger::Read::Fn(WaterDir, "Map/Mountain.json")?;

	let Files = Ledger::Array::Fn(&Doc, "files", LABEL)?;

	for (Index, Item) in Files.iter().enumerate() {
		let Label = format!("{LABEL}: files[{Index}]");

		let Surface = Ledger::Text::Fn(Item, "surface", &Label)?;

		if Surface.is_empty()
			|| Ledger::Text::Fn(Item, "tile", &Label)?.is_empty()
		{
			return Err(format!(
				"Ledger_Malformed: {Label}: `surface` and `tile` must be non-empty"
			));
		}

		Rows.insert(Row_Of::Fn(
			"Map/Tile",
			&Surface,
			"Target/Map/Mountain.json#files",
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
