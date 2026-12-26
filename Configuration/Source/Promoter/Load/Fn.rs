//! # LibraryWater::Promoter::Load::Fn: load Promoter.json
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct>`: reads
//!   `<Root>/Promoter.json` via `Hosted::JSON::Read_Optional`, takes the
//!   `rules` array, and parses each object with string `match` and `class`
//!   fields (optional `template` and `parity` default to empty); returns
//!   `Defaults` when the file or `rules` array is missing, or when no valid
//!   rule parsed.
//! - Refuses nothing: malformed entries are skipped with `continue` and an
//!   empty result falls back to `Defaults` (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not report parse errors or skipped entries; does not validate
//!   `class`, `template`, or `parity` values.

/// Loads `Promoter.json` from `Root`, or returns the defaults.
pub fn Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct> {

	let Some(Value) =
		Hosted::JSON::ReadOptional::Fn(&Root.join("Promoter.json"))

	else {
		return super::Defaults::Fn();
	};

	let Some(List) = Value.get("rules").and_then(|Item| Item.as_array()) else {
		return super::Defaults::Fn();
	};

	let mut Out:Vec<crate::Promoter::Rule::Struct> = Vec::new();

	for Item in List {
		let Some(Match) = Tabular::Record::JSON::Field::Str::Fn(Item, "match")

		else {
			continue;
		};

		let Some(Class) = Tabular::Record::JSON::Field::Str::Fn(Item, "class")

		else {
			continue;
		};

		Out.push(crate::Promoter::Rule::Struct {
			Class:Class.into(),
			Match:Match.into(),
			Parity:Tabular::Record::JSON::Field::Str::Fn(Item, "parity")
				.unwrap_or("")
				.into(),
			Template:Tabular::Record::JSON::Field::Str::Fn(Item, "template")
				.unwrap_or("")
				.into(),
		});
	}

	if Out.is_empty() {
		return super::Defaults::Fn();
	}

	Out
}

use std::path::Path;
