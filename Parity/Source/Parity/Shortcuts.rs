//! # Parity::Parity::Shortcuts: parity-proven Native provider proposals
//!
//! ## Contract
//!
//! - `Fn(WaterDir, Events) -> Result<Value, String>`: reads
//!   `<WaterDir>/Policy.json` (`surfaces[]` with `Surface` and `Effect`),
//!   selects every surface whose policy `Effect` is `Pure` and whose recorded
//!   non-error calls are deterministic (`Args` maps to exactly one `Result`, at
//!   least one call carries both samples), writes `<WaterDir>/Shortcuts.json`
//!   as `{counts:{entries,proposed}, shortcuts:[{Entries:[{Args,Result}],Kind,
//!   Provider:"Native",Surface}]}` sorted by `Surface`/`Args`, and returns the
//!   written value.
//! - `MUST` assign `Kind` from the surface namespace: a `commands` segment is
//!   `handler`, a `languages` segment is `grammar`, a `configuration` segment
//!   is `default`, otherwise `pure`.
//! - `MUST` propose nothing for a surface with no sampled calls, an error call,
//!   or conflicting results for the same `Args`; a missing `Policy.json` yields
//!   an empty proposal.
//! - Refuses a malformed `Policy.json` (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - Determinism is proved only over the bounded recorded samples; calls whose
//!   `Args`/`Result` were not sampled are not part of the proof.
//! - The proposal is written but not applied to the generated table here;
//!   `Emit` promotes the listed surfaces to `Provider: Native`.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use super::Record::Struct;

/// Proposes parity-proven `Provider: Native` shortcuts and writes
/// `<WaterDir>/Shortcuts.json`.
///
/// # Errors
///
/// Returns a path-prefixed error when `Policy.json` is malformed or when
/// `Shortcuts.json` cannot be written.
pub fn Fn(
	WaterDir:&Path,

	Events:&BBTreeMap<String, Vec<Struct>>,
) -> Result<Value, String> {

	let Policy_Path = WaterDir.join("Policy.json");

	let mut Pure:BBTreeSet<String> = BBTreeSet::new();

	if Policy_Path.is_file() {
		let Text = Hosted::File::Read::Fn(&Policy_Path)
			.map_err(|Error| format!("{}: {Error}", Policy_Path.display()))?;

		let Value = Hosted::JSON::Parse::Fn(&Text)
			.map_err(|Error| format!("{}: {Error}", Policy_Path.display()))?;

		let Surfaces = Value
			.get("surfaces")
			.and_then(|Item| Item.as_array())
			.cloned()
			.unwrap_or_default();

		for Item in Surfaces {
			let Surface = Item
				.get("Surface")
				.and_then(|Item| Item.as_str())
				.unwrap_or("");

			if !Surface.is_empty()

				&& Item
					.get("Effect")
					.and_then(|Item| Item.as_str())
					.unwrap_or("")

					== "Pure"
			{
				Pure.insert(Surface.to_string());
			}
		}
	}

	let mut Shortcuts:Vec<Value> = Vec::new();

	let mut Entry_Count = 0usize;

	for Surface in Pure.iter() {
		let Some(Records) = Events.get(Surface) else {
			continue;
		};

		let mut Entries:BBTreeMap<String, String> = BBTreeMap::new();

		let mut Deterministic = true;

		let mut Sampled = false;

		for Record in Records.iter() {
			if Record.Error {
				Deterministic = false;

				break;
			}

			if Record.Args.is_empty() || Record.Result.is_empty() {
				continue;
			}

			Sampled = true;

			match Entries.get(&Record.Args) {
				Some(Existing) if Existing != &Record.Result => {
					Deterministic = false;

					break;
				},

				Some(_) => {},

				None => {
					Entries.insert(Record.Args.clone(), Record.Result.clone());
				},
			}
		}

		if !Deterministic || !Sampled || Entries.is_empty() {
			continue;
		}

		let Items:Vec<Value> = Entries
			.iter()
			.map(|(Args, Result)| json!({ "Args": Args, "Result": Result }))
			.collect();

		Entry_Count += Items.len();

		Shortcuts.push(json!({
			"Entries": Items,
			"Kind": Kind_Of(Surface),
			"Provider": "Native",
			"Surface": Surface,
		}));
	}

	let Value = json!({
		"counts": {
			"entries": Entry_Count,
			"proposed": Shortcuts.len(),
		},
		"shortcuts": Shortcuts,
	});

	Hosted::JSON::Write::Fn(&WaterDir.join("Shortcuts.json"), &Value)?;

	Ok(Value)
}

/// Derives the store index kind from the surface namespace.
pub fn Kind_Of(Surface:&str) -> &'static str {

	let Parts:Vec<&str> = Surface.split('/').collect();

	if Parts.contains(&"commands") {
		return "handler";
	}

	if Parts.contains(&"languages") {
		return "grammar";
	}

	if Parts.contains(&"configuration") {
		return "default";
	}

	"pure"
}
