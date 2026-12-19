//! # Water::Surface: generated FeatureSurface map (ProviderType -> FeatureMethods file)
//!
//! ## What this is
//!
//! Reads `ProviderType::Enum` variants from `Element/Common/.../DTO/ProviderType.rs`
//! and the `FeatureMethods/*.rs` stems, matches each variant to a method file
//! by token overlap (`Provide*`/`Prepare*` prefix, plural `s` stripped), and
//! writes `<water-dir>/Override/Mountain/FeatureSurface.json` plus a ready Rust snippet
//! `<water-dir>/Override/Mountain/FeatureSurface.rs` (`pub fn FeatureSurface(feature_type:ProviderType::Enum) -> Option<&'static str>`).
//! No hand typing of the per-variant match.
//!
//! ## What it refuses
//!
//! - A missing ProviderType file or FeatureMethods dir: `Source_Missing`.

use std::collections::BTreeMap;
use std::path::Path;

/// Generates the FeatureSurface map into `<WaterDir>/Override/Mountain/` (Mountain-owned).
pub fn Fn(Common:&std::path::Path, Mountain:&std::path::Path, WaterDir:&std::path::Path) -> Result<usize, String> {
	let ProviderType = Common.join("Configuration").join("Source").join("LanguageFeature").join("DTO").join("ProviderType.rs");
	let Methods = Mountain.join("Configuration").join("Source").join("Environment").join("LanguageFeatureProvider").join("FeatureMethods");
	let Text = std::fs::read_to_string(&ProviderType).map_err(|_| "Source_Missing".to_string())?;
	let mut Variants:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trim = Line.trim();

		if let Some((Name, Rest)) = Trim.split_once('=') {
			if Rest.trim().trim_end_matches(',').parse::<i64>().is_ok() && Name.chars().next().is_some_and(|Char| Char.is_uppercase()) {
				Variants.push(Name.trim().to_string());
			}
		}
	}

	let mut Files:Vec<String> = Vec::new();

	if let Ok(Items) = std::fs::read_dir(&Methods) {
		for Item in Items.flatten() {
			if Item.path().extension().and_then(|Item| Item.to_str()) == Some("rs") {
				if let Some(Stem) = Item.path().file_stem().and_then(|Item| Item.to_str()) {
					Files.push(Stem.to_string());
				}
			}
		}
	}

	Files.sort();

	if Variants.is_empty() || Files.is_empty() {
		return Err("Source_Missing".into());
	}

	let mut Map:BTreeMap<String, String> = BTreeMap::new();

	// Seed from the manual FeatureSurface arms when present (authoritative
	// aliases such as TypeDefinition/Implementation -> ProvideDefinition).
	if let Ok(Lookup) = std::fs::read_to_string(Mountain.join("Configuration").join("Source").join("Environment").join("LanguageFeatureProvider").join("ProviderLookup.rs")) {
		let mut Pending:Vec<String> = Vec::new();

		for Line in Lookup.lines() {
			let Trim = Line.trim();

			if let Some((_, Rest)) = Trim.split_once("ProviderType::Enum::") {
				let Name = Rest.split(|Char:char| !Char.is_alphanumeric() && Char != '_').next().unwrap_or("").to_string();

				if !Name.is_empty() {
					Pending.push(Name);
				}
			}

			if Trim.starts_with('"') && Trim.contains("Environment/LanguageFeatureProvider/FeatureMethods/") {
				let Surface = Trim.trim_matches(|Char| Char == '"' || Char == ',').to_string();

				for Name in Pending.drain(..) {
					Map.insert(Name, Surface.clone());
				}
			}
		}
	}

	for Variant in Variants.iter() {
		let VariantTokens = Tokens(Variant);
		let VariantKey = Key(Variant);
		let mut Best = String::new();
		let mut BestScore = 0isize;

		for File in Files.iter() {
			let FileTokens = Tokens(File);
			let Matched = VariantTokens.iter().filter(|Token| FileTokens.iter().any(|Item| Same(Token, Item))).count();
			let Whole = Same(&VariantKey, &Key(File));

			if !Whole && (Matched == 0 || Matched < VariantTokens.len()) {
				continue;
			}

			let Wanted = if Variant.starts_with("CallHierarchy") || Variant.starts_with("TypeHierarchy") { File.starts_with("Prepare") } else { File.starts_with("Provide") };
			let Score:isize = (if Whole { 100 } else { 0 }) + (Matched as isize) * 10 + if Wanted { 200 } else { 0 } - (File.len() as isize) / 10;

			if Score > BestScore {
				BestScore = Score;
				Best = File.clone();
			}
		}

		if Best.is_empty() {
			if let Some(File) = Alias(Variant) {
				Best = File.to_string();
			}
		}

		if !Best.is_empty() {
			Map.insert(Variant.clone(), format!("Environment/LanguageFeatureProvider/FeatureMethods/{}", Best));
		}
	}

	// Translate manual paths to VS Code surface names via the name map.
	if let Ok(MapText) = std::fs::read_to_string(WaterDir.join("maps").join("Mountain.json")) {
		if let Ok(MapValue) = serde_json::from_str::<serde_json::Value>(&MapText) {
			if let Some(Rows) = MapValue.get("files").and_then(|Item| Item.as_array()) {
				let mut ByManual:BTreeMap<String, String> = BTreeMap::new();

				for Row in Rows {
					let Manual = Row.get("manual").and_then(|Item| Item.as_str()).unwrap_or("");
					let Candidate = Row.get("candidate").and_then(|Item| Item.as_str()).unwrap_or("");

					if !Manual.is_empty() && !Candidate.is_empty() {
						ByManual.insert(Manual.to_string(), Candidate.to_string());
					}
				}

				for (_, Surface) in Map.iter_mut() {
					if let Some(Candidate) = ByManual.get(Surface) {
						*Surface = Candidate.clone();
					}
				}
			}
		}
	}

	let mut Arms:Vec<String> = Vec::new();

	for (Variant, Surface) in Map.iter() {
		Arms.push(format!("\t\tProviderType::Enum::{} => Some(\"{}\"),", Variant, Surface));
	}

	let Snippet = format!(
		"/// Generated by Water (Surface::Fn); do not edit.\n#[cfg(feature = \"Water_Generated\")]\npub fn FeatureSurface(feature_type:ProviderType::Enum) -> Option<&'static str> {{\n\tmatch feature_type {{\n{}\n\t\t_ => None,\n\t}}\n}}\n",
		Arms.join("\n")
	);

	let Out = WaterDir.join("maps");

	std::fs::create_dir_all(&Out).map_err(|Error| Error.to_string())?;
	let Generated = WaterDir.join("Generated").join("Water");

	std::fs::create_dir_all(&Generated).map_err(|Error| Error.to_string())?;
	std::fs::write(Generated.join("FeatureSurface.rs"), Snippet).map_err(|Error| Error.to_string())?;
	std::fs::write(Generated.join("FeatureSurface.json"), serde_json::to_string_pretty(&Map).unwrap_or_default()).map_err(|Error| Error.to_string())?;

	Ok(Map.len())
}

fn Tokens(Name:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();
	let mut Current = String::new();

	for Char in Name.chars() {
		if Char.is_uppercase() && !Current.is_empty() {
			Out.push(Current.to_lowercase());
			Current.clear();
		}

		if Char.is_alphanumeric() {
			Current.push(Char);
		}
	}

	if !Current.is_empty() {
		Out.push(Current.to_lowercase());
	}

	Out.into_iter().filter(|Token| !matches!(Token.as_str(), "provide" | "prepare" | "full" | "items" | "edits")).collect()
}

fn Same(A:&str, B:&str) -> bool {
	if A == B {
		return true;
	}

	for (Short, Long) in [(A, B), (B, A)] {
		if format!("{}s", Short) == Long || format!("{}es", Short) == Long {
			return true;
		}

		if Short == "lens" && Long == "lenses" {
			return true;
		}
	}

	false
}

/// The whole-name key: lowercase alphanumeric, `provide`/`prepare` prefix removed.
fn Key(Name:&str) -> String {
	let Lower = Name.to_lowercase();

	let Stem = Lower.strip_prefix("provide").or_else(|| Lower.strip_prefix("prepare")).unwrap_or(&Lower);

	Stem.chars().filter(|Char| Char.is_alphanumeric()).collect()
}

/// Variants the hand-written map folds into `ProvideDefinition`.
fn Alias(Variant:&str) -> Option<&'static str> {
	match Variant {
		"Implementation" | "TypeDefinition" => Some("ProvideDefinition"),

		_ => None,
	}
}
