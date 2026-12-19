//! # Promoter::Load: read promoter.json or fall back to defaults
//!
//! ## What this is
//!
//! Loads `promoter.json` from the repository root: `{ "rules": [ { "match",
//! "class", "template", "parity" } ] }`. When the file is missing or invalid,
//! the default rules are returned: `Node/*` and `ExtHostRpc/*` mechanical,
//! `VSCodeApi/window/show*` null-ack mechanical.
//!
//! ## What it refuses
//!
//! - A malformed file: defaults are used instead of failing the loop.

use std::path::Path;

/// Default promoter rules.
pub fn Defaults() -> Vec<crate::Promoter::Rule::Struct> {
	vec![
		crate::Promoter::Rule::Struct {
			Match:"Node/*".into(),

			Class:"mechanical".into(),

			Template:"rust-node".into(),

			Parity:"recorded".into(),
		},
		crate::Promoter::Rule::Struct {
			Match:"ExtHostRpc/*".into(),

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
		crate::Promoter::Rule::Struct {
			Match:"VSCodeApi/window/show*".into(),

			Class:"mechanical".into(),

			Template:"discard-noop".into(),

			Parity:"nullack".into(),
		},
	]
}

/// Loads `promoter.json` from `Root`, or returns the defaults.
pub fn Fn(Root:&Path) -> Vec<crate::Promoter::Rule::Struct> {
	let Ok(Text) = std::fs::read_to_string(Root.join("promoter.json")) else {
		return Defaults();
	};

	let Ok(Value) = serde_json::from_str::<serde_json::Value>(&Text) else {
		return Defaults();
	};

	let Some(List) = Value.get("rules").and_then(|Item| Item.as_array()) else {
		return Defaults();
	};

	let mut Out:Vec<crate::Promoter::Rule::Struct> = Vec::new();

	for Item in List {
		let Some(Match) = Item.get("match").and_then(|Value| Value.as_str())
		else {
			continue;
		};

		let Some(Class) = Item.get("class").and_then(|Value| Value.as_str())
		else {
			continue;
		};

		let Template =
			Item.get("template").and_then(|Value| Value.as_str()).unwrap_or("");

		let Parity =
			Item.get("parity").and_then(|Value| Value.as_str()).unwrap_or("");

		Out.push(crate::Promoter::Rule::Struct {
			Match:Match.into(),
			Class:Class.into(),
			Template:Template.into(),
			Parity:Parity.into(),
		});
	}

	if Out.is_empty() {
		return Defaults();
	}

	Out
}
