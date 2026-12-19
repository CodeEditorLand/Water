//! # Water::Map: the Mountain name map (manual file ↔ Tile ↔ surface)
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

/// Builds the Mountain name map into `<WaterDir>/maps/Mountain.json`.
pub fn Fn(
	Mountain:&std::path::Path,

	WaterDir:&std::path::Path,
) -> Result<usize, String> {
	let Source = Mountain.join("Configuration").join("Source");

	if !Source.is_dir() {
		return Err("Source_Missing".into());
	}

	let Dictionary:Vec<String> =
		std::fs::read_to_string(WaterDir.join("dictionary.json"))
			.ok()
			.and_then(|Text| {
				serde_json::from_str::<serde_json::Value>(&Text).ok()
			})
			.and_then(|Value| {
				Value.get("surfaces").and_then(|Item| Item.as_array()).cloned()
			})
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| {
						Item.as_str().map(|Text| Text.to_string())
					})
					.collect()
			})
			.unwrap_or_default();

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Walk(&Source, &mut Files);

	Files.sort();

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for File in Files.iter() {
		let Relative = File.strip_prefix(&Source).unwrap_or(File);

		let Surface = Relative
			.to_string_lossy()
			.trim_end_matches(".rs")
			.replace('\\', "/");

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
				.filter(|Token| FileTokens.contains(Token))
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
			"file": Relative.to_string_lossy(),
			"match": (if BestScore == 0 {
			"none"
		} else if FileTokens.iter().all(|Token| Tokens(&Best).contains(Token)) {
			"exact"
		} else {
			"fuzzy"
		}),
			"score": BestScore,
			"manual": Surface,
			"surface": if BestScore == 0 { String::new() } else { Best.clone() },
			"tile": if BestScore == 0 { String::new() } else { format!("Mountain/{}", Best) }
		}));
	}

	let Map = serde_json::json!({ "files": Rows, "route": "Mountain" });

	let Out = WaterDir.join("maps");

	std::fs::create_dir_all(&Out).map_err(|Error| Error.to_string())?;

	std::fs::write(
		Out.join("Mountain.json"),
		serde_json::to_string_pretty(&Map).unwrap_or_default(),
	)
	.map_err(|Error| Error.to_string())?;

	Ok(Files.len())
}

fn Walk(Dir:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {
	let Ok(Items) = std::fs::read_dir(Dir) else {
		return;
	};

	for Item in Items.flatten() {
		let Path = Item.path();

		if Path.is_dir() {
			Walk(&Path, Out);
		} else if Path.extension().and_then(|Item| Item.to_str()) == Some("rs")
		{
			Out.push(Path);
		}
	}
}

fn Tokens(Name:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Current = String::new();

	for Char in Name.chars() {
		if Char.is_uppercase() && !Current.is_empty() {
			Out.push(Current.to_lowercase());

			Current = String::new();
		}

		if Char.is_alphanumeric() {
			Current.push(Char);
		}
	}

	if !Current.is_empty() {
		Out.push(Current.to_lowercase());
	}

	Out
}
