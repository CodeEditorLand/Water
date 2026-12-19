//! # WaterMap::Map: the Mountain name map (manual file ↔ Tile ↔ surface)
//!
//! ## What this is
//!
//! Scans `Element/Mountain/Configuration/Source/**/*.rs`, derives the Tile
//! identity from the relative path (`Mountain/<Relative without .rs>`), fuzzy
//! matches each file against the generated `dictionary.json` surfaces by
//! token overlap, and writes `<water-dir>/maps/Mountain.json`.
//!
//! ## What it refuses
//!
//! - A missing Mountain source root: `Source_Missing`.
//! - A missing, unreadable or malformed `<WaterDir>/dictionary.json`, or one
//!   with an empty `surfaces` list: `Dictionary_Missing`.

use crate::Token::{Same, Tokens};

/// Builds the Mountain name map into `<WaterDir>/maps/Mountain.json`.
pub fn Fn(
	Mountain:&std::path::Path,

	WaterDir:&std::path::Path,
) -> Result<usize, String> {
	let Source = Mountain.join("Configuration").join("Source");

	if !Source.is_dir() {
		return Err("Source_Missing".into());
	}

	let DictionaryText = crate::File::Read(&WaterDir.join("dictionary.json"))
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let DictionaryValue = Tabular::JSON::Parse(&DictionaryText)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Dictionary:Vec<String> =
		Tabular::JSON::Strings(&DictionaryValue, "surfaces");

	if Dictionary.is_empty() {
		return Err("Dictionary_Missing".into());
	}

	let Files = crate::Walk::Files(&Source, Some("rs"));

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for File in Files.iter() {
		let RelativeText = Spatial::Path::Relative_Or(&Source, File);

		let Surface =
			Spatial::Path::Strip_Suffix(&RelativeText, ".rs").to_string();

		let Stem = File
			.file_stem()
			.and_then(|Item| Item.to_str())
			.unwrap_or("")
			.to_string();

		let FileTokens = Tokens(&Stem);

		let mut Best = String::new();

		let mut BestScore = 0usize;

		for Item in Dictionary.iter() {
			let Member = Item.rsplit('/').next().unwrap_or(Item);

			let Shared = Tokens(&Member)
				.iter()
				.filter(|Token| FileTokens.iter().any(|Item| Same(Token, Item)))
				.count();

			if Shared > BestScore {
				BestScore = Shared;

				Best = Item.clone();
			}
		}

		let Required = if FileTokens.len() > 1 { 2 } else { 1 };

		if BestScore < Required {
			BestScore = 0;

			Best.clear();
		}

		Rows.push(serde_json::json!({
			"candidate": Best,
			"file": RelativeText,
			"manual": Surface,
			"match": (if BestScore == 0 {
			"none"
		} else if FileTokens.iter().all(|Token| Tokens(&Best).iter().any(|Item| Same(Token, Item))) {
			"exact"
		} else {
			"fuzzy"
		}),
			"score": BestScore,
			"surface": if BestScore == 0 { String::new() } else { Best.clone() },
			"tile": if BestScore == 0 { String::new() } else { format!("Mountain/{}", Best) }
		}));
	}

	let Map = serde_json::json!({ "files": Rows, "route": "Mountain" });

	let Out = WaterDir.join("maps");

	crate::File::Ensure(&Out)?;

	crate::JSON::Write(&Out.join("Mountain.json"), &Map)?;

	Ok(Files.len())
}
