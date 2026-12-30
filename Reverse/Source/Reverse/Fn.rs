//! # Reverse::Reverse::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Reverse::Reverse`; the parent router contract applies.

/// Runs the reverse pass, writes `<WaterDir>/Reverse.json` and the Mountain
/// stubs, and returns the written JSON value.
///
/// # Errors
///
/// Returns an `Err` naming the path when the schema, dictionary, map or events
/// input is missing or malformed, when an event row lacks a non-empty string
/// `Port`, when the naming gate refuses an identifier, or when generated
/// source does not parse as Rust.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Model = Core::Input::Schema::Fn(WaterDir)?;

	let Dictionary = Core::Input::Dictionary::Fn(WaterDir)?;

	let Schema_Declared = crate::Identity::Declared::Fn(&Model);

	let Aliases = crate::Identity::Aliases::Fn(&Model, &Dictionary);

	let Dictionary_Distinct:BBTreeSet<String> = Dictionary
		.iter()
		.filter(|Item| !Aliases.contains(*Item))
		.cloned()
		.collect();

	let Declared = crate::Identity::Union::Fn(&Model, &Dictionary);

	let Emitted =
		Emitted_Of::Fn(WaterDir, &Schema_Declared, &Dictionary_Distinct)?;

	let (Observed, Unmatched) =
		Observed_Of::Fn(WaterDir, &Schema_Declared, &Dictionary_Distinct)?;

	// Schema statuses stay schema-scoped: schema-first normalization maps
	// full-path ports onto schema symbols, so every schema-declared surface is
	// observed, emitted or declared-only. Dictionary-only observed surfaces are
	// counted separately and never become artifacts.
	let Schema_Observed:BBTreeSet<String> = Observed
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Dictionary_Observed:BBTreeSet<String> = Observed
		.iter()
		.filter(|Item| !Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Schema_Emitted:BBTreeSet<String> = Emitted
		.iter()
		.filter(|Item| Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Declared_Only:BBTreeSet<String> = Schema_Declared
		.iter()
		.filter(|Item| {
			!Schema_Observed.contains(*Item) && !Schema_Emitted.contains(*Item)
		})
		.cloned()
		.collect();

	let Dictionary_Only:BBTreeSet<String> = Declared
		.iter()
		.filter(|Item| !Schema_Declared.contains(*Item))
		.cloned()
		.collect();

	let Artifacts:BBTreeSet<String> = Schema_Declared.clone();

	crate::Identity::Gate::Fn(&Artifacts, &Model, &Dictionary)?;

	let Paths = Write_Artifacts::Fn(
		WaterDir,

		&Artifacts,

		&Schema_Observed,

		&Schema_Emitted,
	)?;

	let Value = json!({
		"aliases": Aliases.iter().collect::<Vec<&String>>(),
		"artifacts": Paths,
		"counts": {
			"aliases": Aliases.len(),
			"artifacts": Paths.len(),
			"declared": Declared.len(),
			"declared_only": Declared_Only.len(),
			"dictionary_observed": Dictionary_Observed.len(),
			"dictionary_only": Dictionary_Only.len(),
			"emitted": Emitted.len(),
			"observed": Observed.len(),
			"schema_observed": Schema_Observed.len(),
			"unmatched": Unmatched.len(),
		},
		"declared_only": Declared_Only.iter().collect::<Vec<&String>>(),
		"dictionary_only": Dictionary_Only.iter().collect::<Vec<&String>>(),
		"observed": Observed.iter().collect::<Vec<&String>>(),
		"unmatched": Unmatched.iter().collect::<Vec<&String>>(),
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("Reverse.json"), &Value)?;

	Ok(Value)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use super::{
	Artifact::Write_Artifacts,
	Input::{Emitted_Of, Observed_Of},
};
