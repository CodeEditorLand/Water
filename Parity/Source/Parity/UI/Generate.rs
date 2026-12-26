//! # Parity::Parity::UI::Generate: Generate
//!
//! ## Contract
//!
//! - Leaf `Generate` of `Parity::Parity::UI`; the parent router contract
//!   applies.

/// Generates deterministic UI scenarios from `<Repo>/extensions/*/package.json`
/// contribution manifests and writes `<WaterDir>/UI.json`.
///
/// Scenarios are deduplicated by `ID` and sorted by `ID`; `counts` reports the
/// unique `commands`, `menus`, `views` and total `scenarios`.
///
/// # Errors
///
/// Returns a path-prefixed parse error for a malformed extension
/// `package.json`, or the write error of `Hosted::JSON::Write`.
pub fn Fn(Repo:&Path, WaterDir:&Path) -> Result<Value, String> {

	let Extensions = Repo.join("extensions");

	let mut By_ID:BBTreeMap<String, Value> = BBTreeMap::new();

	for Entry in Hosted::Walk::Entries::Fn(&Extensions) {
		let PackagePath = Entry.join("package.json");

		if !PackagePath.is_file() {
			continue;
		}

		let Package = Hosted::JSON::Read::Fn(&PackagePath)
			.map_err(|Error| format!("{}: {Error}", PackagePath.display()))?;

		for Scenario in Scenarios_From_Package::Fn(&Package) {
			let Some(ID) =
				Scenario.get("Id").and_then(Value::as_str).map(str::to_string)

			else {
				continue;
			};

			By_ID.entry(ID).or_insert(Scenario);
		}
	}

	let Scenarios:Vec<Value> = By_ID.into_values().collect();

	let mut Commands = 0u64;

	let mut Menus = 0u64;

	let mut Views = 0u64;

	for Scenario in Scenarios.iter() {
		match Scenario.get("Kind").and_then(Value::as_str).unwrap_or("") {
			"command" => Commands += 1,

			"menu" => Menus += 1,

			"view" => Views += 1,

			_ => {},
		}
	}

	let Value = json!({
		"counts": {
			"commands": Commands,
			"menus": Menus,
			"scenarios": Scenarios.len(),
			"views": Views,
		},
		"scenarios": Scenarios,
		"source": Slashed::Fn(&Extensions),
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("UI.json"), &Value)?;

	Ok(Value)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use super::Scenarios::{Scenarios_From_Package, Slashed};
