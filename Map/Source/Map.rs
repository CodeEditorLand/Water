//! # Map::Map: the schema surface name map (surface ↔ Tile)
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<usize, String>`: reads the deduplicated sorted
//!   surfaces from `<WaterDir>/dictionary.json`, writes one exact row per
//!   surface to `<WaterDir>/Map/Mountain.json` with `candidate` and `surface`
//!   equal to the surface, `tile` as `Mountain/<surface>`, `match` as `exact`
//!   and `score` as `1`, and returns the row count.
//! - `MUST` derive every row from the schema surface dictionary only; it never
//!   scans Mountain sources and never records file or manual provenance.
//! - Refuses a missing, unreadable or malformed `<WaterDir>/dictionary.json` or
//!   an empty `surfaces` list (`Dictionary_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Rows cover only the surfaces present in `dictionary.json`; no fuzzy
//!   matching or fallback is performed.
//! - Does not check that a surface exists in the Reverse stubs.

use std::collections::BTreeSet;

/// Builds the schema surface name map into `<WaterDir>/Map/Mountain.json`.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when `dictionary.json` cannot be read, parsed
/// or yields no surfaces, and the write error when the map cannot be written.
pub fn Fn(WaterDir:&std::path::Path) -> Result<usize, String> {
	let DictionaryText = crate::File::Read(&WaterDir.join("dictionary.json"))
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let DictionaryValue = Tabular::JSON::Parse(&DictionaryText)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Dictionary:BTreeSet<String> =
		Tabular::JSON::Strings(&DictionaryValue, "surfaces")
			.into_iter()
			.collect();

	if Dictionary.is_empty() {
		return Err("Dictionary_Missing".into());
	}

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for Surface in Dictionary.iter() {
		Rows.push(serde_json::json!({
			"candidate": Surface,
			"match": "exact",
			"score": 1,
			"surface": Surface,
			"tile": format!("Mountain/{}", Surface)
		}));
	}

	let Map = serde_json::json!({ "files": Rows, "route": "Mountain" });

	let Out = WaterDir.join("Map");

	crate::File::Ensure(&Out)?;

	crate::JSON::Write(&Out.join("Mountain.json"), &Map)?;

	Ok(Rows.len())
}
