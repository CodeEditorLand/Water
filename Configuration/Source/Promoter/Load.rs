//! # LibraryWater::Promoter::Load: read Promoter.json or fall back to defaults
//!
//! ## Contract
//!
//! - `Base() -> Vec<crate::Promoter::Rule::Struct>`: returns the three base
//!   rules shared by defaults and the CLI: `Node/*` mechanical `rust-node`
//!   recorded, `ExtHostRPC/*` mechanical `relay-row` passthrough, and
//!   `Example/*` passthrough `passthrough` recorded.
//! - `Defaults() -> Vec<crate::Promoter::Rule::Struct>`: returns `Base()` plus
//!   `VSCodeAPI/window/show*` mechanical `discard-noop` nullack.
//! - `Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct>`: reads
//!   `<Root>/Promoter.json` via `Hosted::JSON::Read_Optional`, takes the
//!   `rules` array, and parses each object with string `match` and `class`
//!   fields (optional `template` and `parity` default to empty); returns
//!   `Defaults()` when the file or `rules` array is missing, or when no valid
//!   rule parsed.
//! - Refuses nothing: never returns an error; malformed entries are skipped
//!   with `continue` and an empty result falls back to `Defaults()` (mechanism:
//!   `Option`/`match`).
//!
//! ## Limits
//!
//! - Does not report parse errors or skipped entries.
//! - Does not validate `class`, `template`, or `parity` values.
//! - Reads only the top-level lowercase `rules`, `match`, `class`, `template`
//!   and `parity` keys.

use std::path::Path;

/// Returns the three base built-in promoter rules.
pub fn Base() -> Vec<crate::Promoter::Rule::Struct> {

	vec![
		crate::Promoter::Rule::Struct {
			Match:"Node/*".into(),

			Class:"mechanical".into(),

			Template:"rust-node".into(),

			Parity:"recorded".into(),
		},

		crate::Promoter::Rule::Struct {
			Match:"ExtHostRPC/*".into(),

			Class:"mechanical".into(),

			Template:"relay-row".into(),

			Parity:"passthrough".into(),
		},

		crate::Promoter::Rule::Struct {
			Match:"Example/*".into(),

			Class:"passthrough".into(),

			Template:"passthrough".into(),

			Parity:"recorded".into(),
		},
	]
}

/// Returns the built-in promoter rules.
pub fn Defaults() -> Vec<crate::Promoter::Rule::Struct> {

	let mut Rules = Base();

	Rules.push(crate::Promoter::Rule::Struct {
		Match:"VSCodeAPI/window/show*".into(),

		Class:"mechanical".into(),

		Template:"discard-noop".into(),

		Parity:"nullack".into(),
	});

	Rules
}

/// Loads `Promoter.json` from `Root`, or returns the defaults.
pub fn Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct> {

	let Some(Value) =
		Hosted::JSON::ReadOptional::Fn(&Root.join("Promoter.json"))

	else {
		return Defaults();
	};

	let Some(List) = Value.get("rules").and_then(|Item| Item.as_array()) else {
		return Defaults();
	};

	let mut Out:Vec<crate::Promoter::Rule::Struct> = Vec::new();

	for Item in List {
		let Some(Match) = Tabular::JSON::Str(Item, "match") else {
			continue;
		};

		let Some(Class) = Tabular::JSON::Str(Item, "class") else {
			continue;
		};

		Out.push(crate::Promoter::Rule::Struct {
			Class:Class.into(),
			Match:Match.into(),
			Parity:Tabular::JSON::Str(Item, "parity").unwrap_or("").into(),
			Template:Tabular::JSON::Str(Item, "template").unwrap_or("").into(),
		});
	}

	if Out.is_empty() {
		return Defaults();
	}

	Out
}
