//! # Coverage::Coverage::Observe::Emitted_Of: emitted surfaces
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<BBTreeSet<String>, String>`: emitted surfaces
//!   from exact map rows (`Map/Mountain.json` fields) and generated Water
//!   artifacts (`Generated/Water/**` JSON keys and string values, `.rs`
//!   stems).
//! - Refuses a missing map (`Map_Missing`), a map without a `files` array, and
//!   malformed generated JSON with the file path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads `Map/Mountain.json` only; no other map location.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Coverage::Support::Insert;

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
			match File.extension().and_then(|Item| Item.to_str()) {
				Some("json") => {
					let Value =
						Hosted::JSON::Read::Fn(&File).map_err(|Error| {
							format!("{}: {}", File.display(), Error)
						})?;

					let Object = Value.as_object().ok_or_else(|| {
						format!("{}: expected a JSON object", File.display())
					})?;

					for (Key, Value) in Object.iter() {
						Insert::Fn(&mut Out, Key);

						if let Some(Name) = Value.as_str() {
							Insert::Fn(&mut Out, Name);
						}
					}
				},

				Some("rs") => {
					if let Some(Stem) =
						File.file_stem().and_then(|Item| Item.to_str())
					{
						Insert::Fn(&mut Out, Stem);
					}
				},

				_ => {},
			}
		}
	}

	Ok(Out)
}
