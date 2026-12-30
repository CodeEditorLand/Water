//! # Coverage::Coverage::Observe::Emitted_Of: emitted surfaces
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: emitted surfaces from
//!   exact map rows (`Map/Mountain.json` fields) and generated Water artifacts
//!   (`Generated/Water/**` `.rs` stems of the typed projections).
//! - Refuses a missing map (`Map_Missing`) and a map without a `files` array
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads `Map/Mountain.json` only; no other map location.

/// Emitted surfaces from exact map rows and generated Water artifacts.
pub(crate) fn Fn(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let MapPath = WaterDir.join("Map").join("Mountain.json");

	let Map = Hosted::Map::Read::Fn(&MapPath).map_err(|Error| {
		match &Error {
			Hosted::Map::Error::Enum::Read(_) => {
				format!("Map_Missing: {}", MapPath.display())
			},

			_ => format!("{}: {}", MapPath.display(), Error.Message()),
		}
	})?;

	let Rows = Hosted::Map::Rows::Fn(&Map).ok_or_else(|| {
		format!("{}: missing `files` array", MapPath.display())
	})?;

	for Row in Hosted::Map::Exact::Fn(Rows) {
		for Name in Hosted::Map::Fields::Fn(Row) {
			Insert::Fn(&mut Out, Name);
		}
	}

	let Generated = WaterDir.join("Generated").join("Water");

	if Generated.is_dir() {
		for File in Hosted::Walk::Files::Fn(&Generated, None) {
			if File.extension().and_then(|Item| Item.to_str()) == Some("rs") {
				if let Some(Stem) =
					File.file_stem().and_then(|Item| Item.to_str())

				{
					Insert::Fn(&mut Out, Stem);
				}
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Coverage::Support::Insert;
