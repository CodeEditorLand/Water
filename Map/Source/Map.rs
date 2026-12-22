//! # Map::Map: the schema surface name map (surface ↔ Tile)
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<usize, String>`: reads the deduplicated sorted
//!   surfaces from `<WaterDir>/Dictionary.json`, unions every observed surface
//!   from `Hosted::Coverage::ObservedIn::Fn` (`<WaterDir>/Coverage.json`, else
//!   `<WaterDir>/Target/Coverage.json`), drops non-canonical bare names
//!   (`Hosted::Coverage::Canonical::Fn`), writes one exact row per surface to
//!   `<WaterDir>/Map/Mountain.json` with `candidate` and `surface` equal to the
//!   surface, `tile` as `Mountain/<surface>`, `match` as `exact` and `score` as
//!   `1`, and returns the row count.
//! - `MUST` derive every row from the augmented candidate dictionary only; it
//!   never scans Mountain sources and never records file or manual provenance.
//! - Refuses a missing, unreadable or malformed `<WaterDir>/Dictionary.json`,
//!   malformed coverage, or an empty candidate set (`Dictionary_Missing`)
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Rows cover only the surfaces present in the augmented dictionary; no fuzzy
//!   matching or fallback is performed.
//! - Does not check that a surface exists in the Reverse stubs.

/// Builds the schema surface name map into `<WaterDir>/Map/Mountain.json`.
///
/// # Errors
///
/// Returns `Dictionary_Missing` when `Dictionary.json` cannot be read, parsed
/// or the augmented candidate set is empty, a `Coverage_Unreadable` error when
/// `Coverage.json` is malformed, and the write error when the map cannot be
/// written.
pub fn Fn(WaterDir:&std::path::Path) -> Result<usize, String> {

	let mut Dictionary = Hosted::Dictionary::ReadUnchecked::Fn(
		&WaterDir.join("Dictionary.json"),
	)
	.map_err(|_| "Dictionary_Missing".to_string())?;

	Dictionary.extend(Hosted::Coverage::ObservedIn::Fn(WaterDir).map_err(
		|Error| format!("Coverage_Unreadable: {}", Error.Message()),
	)?);

	Dictionary.retain(|Name| Hosted::Coverage::Canonical::Fn(Name));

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

	Hosted::File::Ensure::Fn(&Out)?;

	Hosted::JSON::Write::Fn(&Out.join("Mountain.json"), &Map)?;

	Ok(Rows.len())
}
