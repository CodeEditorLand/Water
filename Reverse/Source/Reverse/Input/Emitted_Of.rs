//! # Reverse::Reverse::Input::Emitted_Of: Emitted Of
//!
//! ## Contract
//!
//! - Leaf `Emitted_Of` of `Reverse::Reverse::Input`; the parent router contract
//!   applies.

/// Emitted surfaces from exact `Map/Mountain.json` rows (`surface`,
/// `candidate`, `tile`). Fuzzy/none rows are gap rows and are not emitted.
pub(in crate::Reverse) fn Fn(
	WaterDir:&Path,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Result<BBTreeSet<String>, String> {

	let Path = WaterDir.join("Map").join("Mountain.json");

	let Map = Hosted::Map::Read::Fn(&Path).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Enum::Read(_) => {
				format!("Map_Missing: {}", Path.display())
			},

			_ => format!("{}: {}", Path.display(), Error.Message()),
		}
	})?;

	let Rows = Hosted::Map::Rows::Fn(&Map)
		.ok_or_else(|| format!("{}: missing `files` array", Path.display()))?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Row in Hosted::Map::Exact::Fn(Rows) {
		for Name in Hosted::Map::Fields::Fn(Row) {
			if let Some(Symbol) =
				crate::Identity::Preferred::Fn(Name, Schema, Dictionary)

			{
				Out.insert(Symbol);
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
