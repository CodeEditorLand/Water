//! # Parity::Parity::Replay::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Parity::Parity::Replay`; the parent router contract applies.

/// Replays recorded calls against the generated contract handlers.
///
/// # Errors
///
/// Returns a path-prefixed parse error when `Surfaces.rs` is malformed.
pub fn Fn(
	WaterDir:&Path,

	Events:&BBTreeMap<String, Vec<Struct>>,
) -> Result<Value, String> {

	let (Providers, Native) = Surfaces_Of::Fn(WaterDir)?;

	let mut Index:BBTreeMap<(String, String), BBTreeSet<String>> =
		BBTreeMap::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error
				|| Record.Args.is_empty()

				|| Record.Result.is_empty()

			{
				continue;
			}

			Index
				.entry((Surface.clone(), Record.Args.clone()))
				.or_default()
				.insert(Record.Result.clone());
		}
	}

	let mut Match = 0u64;

	let mut Mismatch = 0u64;

	let mut Expected = 0u64;

	let mut Skipped = 0u64;

	let mut Skipped_Args = 0u64;

	let mut Skipped_Error = 0u64;

	let mut Classes:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Diffs:BBTreeSet<(String, String, String, String, String, String)> =
		BBTreeSet::new();

	for (Surface, Records) in Events.iter() {
		for Record in Records.iter() {
			if Record.Error || Record.Args.is_empty() {
				Skipped += 1;

				if Record.Error {
					Skipped_Error += 1;
				} else {
					Skipped_Args += 1;
				}

				continue;
			}

			let Provider = Providers
				.get(Surface)
				.map(|Item| Item.Provider.clone())
				.unwrap_or_else(|| "Passthrough".to_string());

			let Replayed = Replay_One::Fn(
				&Provider,

				Surface,

				&Record.Args,

				&Index,

				&Native,
			);

			if Replayed == Ok(Record.Result.clone()) {
				Match += 1;
			} else {
				Mismatch += 1;

				let Class = Diff_Class::Fn(&Provider, &Replayed);

				if Diff_Expected::Fn(Class) {
					Expected += 1;
				}

				*Classes.entry(Class.to_string()).or_default() += 1;

				Diffs.insert((
					Surface.clone(),

					Record.Args.clone(),

					Provider.clone(),

					Record.Result.clone(),

					Replayed.unwrap_or_else(|Error| format!("Err:{Error}")),

					Class.to_string(),
				));
			}
		}
	}

	let Diff_Values:Vec<Value> = Diffs
		.into_iter()
		.map(|(Surface, Args, Provider, Recorded, Replayed, Class)| {
			let Expected = Diff_Expected::Fn(&Class);

			json!({
				"Args": Args,
				"Class": Class,
				"Expected": Expected,
				"Provider": Provider,
				"Recorded": Recorded,
				"Replayed": Replayed,
				"Surface": Surface,
			})
		})
		.collect();

	Ok(json!({
		"basis": Basis::Const,
		"classes": Classes,
		"counts": {
			"args": Match + Mismatch,
			"expected": Expected,
			"match": Match,
			"mismatch": Mismatch,
			"skipped": Skipped,
			"skipped_args": Skipped_Args,
			"skipped_error": Skipped_Error,
		},
		"diffs": Diff_Values,
	}))
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::Parity::Record::Struct;

use super::{
	Contract::Basis,
	Diff_Class,
	Diff_Expected,
	Replay_One,
	Surfaces_Of,
};
