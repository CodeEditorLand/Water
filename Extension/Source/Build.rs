//! # Extension::Build: write the extension package
//!
//! ## What this is
//!
//! Writes a runnable VS Code extension folder: `extension.js` (the compiled
//! `Extension.ts`), `package.json` (generated: name `water-probe`, main
//! `extension.js`, activation `*`, commands `waterProbe.fuzz`,
//! `waterProbe.find` and `waterProbe.ui`, engines vscode), `dictionary.json`
//! (copied from the Water directory; the extension reads it to fuzz the
//! declared surfaces), `FuzzSkip.json` (generated from
//! `<WaterDir>/policy.json`: the per-strategy maps `FuzzSkip` (Skip/External),
//! `Fuzzable` (Fuzz), `Mock` (Mock/Interactive) and `Sandbox`
//! (Sandbox/Mutating), loaded by `Extension.ts` at activation) and `API.json`
//! (synthetic path only: the first-overload parameter map from
//! `schema.json`'s `api` section, keyed `Namespace.Name`, loaded by
//! `Extension.ts` to synthesize typed arguments).
//!
//! `Build::Synthetic::Fn` additionally reads `schema.json`
//! (`WaterSchema::Model`) and delegates to `Extension::Synthetic`, generating
//! contributes and call sites for every exact `languages.register*Provider`
//! schema method.
//!
//! ## What it refuses
//!
//! - A missing dictionary: `Dictionary_Missing`.
//! - A missing policy (`<WaterDir>/policy.json` or explicit policy path):
//!   `Policy_Missing`.
//! - A malformed policy: `Policy_Invalid: <reason>`.
//! - A missing or invalid schema (synthetic path): `Schema_Missing` /
//!   `Schema_Invalid`.

use std::path::{Path, PathBuf};

/// One surface row read from `policy.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy_Surface {
	/// Exact dictionary surface (Port) name.
	pub Surface:String,

	/// Policy effect classification (`Pure`, `Read`, `Notify`, `Interactive`,
	/// `Mutating`, `External`).
	pub Effect:String,

	/// Policy strategy classification (`Fuzz`, `Mock`, `Sandbox`, `Skip`).
	pub Strategy:String,

	/// Whether the fuzzer must skip this surface.
	pub Skip:bool,

	/// Human-readable reason (empty for fuzzable surfaces).
	pub Reason:String,

	/// Policy channel classification.
	pub Channel:String,
}

/// Parses `policy.json` text into validated surface rows.
pub fn Parse_Policy(Text:&str) -> Result<Vec<Policy_Surface>, String> {
	let Value:serde_json::Value = serde_json::from_str(Text)
		.map_err(|Error| format!("Policy_Invalid: {Error}"))?;

	let Surfaces = Value
		.get("surfaces")
		.and_then(|Each| Each.as_array())
		.ok_or_else(|| "Policy_Invalid: missing surfaces array".to_string())?;

	let mut Out:Vec<Policy_Surface> = Vec::with_capacity(Surfaces.len());

	for (Index, Entry) in Surfaces.iter().enumerate() {
		let Object = Entry.as_object().ok_or_else(|| {
			format!("Policy_Invalid: surfaces[{Index}] is not an object")
		})?;

		let Surface = Object
			.get("Surface")
			.and_then(|Each| Each.as_str())
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				format!("Policy_Invalid: surfaces[{Index}].Surface missing")
			})?
			.to_string();

		let Effect = Optional_String(Object, "Effect", Index)?;

		let Skip_Raw = match Object.get("Skip") {
			Some(Value) => {
				Some(Value.as_bool().ok_or_else(|| {
					format!(
						"Policy_Invalid: surfaces[{Index}].Skip is not a \
						 boolean"
					)
				})?)
			},

			None => None,
		};

		let Strategy_Given = Optional_String(Object, "Strategy", Index)?;

		// Backwards compatibility: a policy without `Strategy` derives it
		// from the legacy `Skip` flag.
		let Strategy = if Strategy_Given.is_empty() {
			if Skip_Raw.unwrap_or(false) {
				"Skip".to_string()
			} else {
				"Fuzz".to_string()
			}
		} else {
			match Strategy_Given.as_str() {
				"Fuzz" | "Mock" | "Sandbox" | "Skip" => Strategy_Given,

				Other => {
					return Err(format!(
						"Policy_Invalid: surfaces[{Index}].Strategy is not \
						 one of Fuzz, Mock, Sandbox, Skip: {Other}"
					));
				},
			}
		};

		let Skip = Skip_Raw.unwrap_or(false) || Strategy == "Skip";

		let Reason = Optional_String(Object, "Reason", Index)?;

		let Channel = Optional_String(Object, "Channel", Index)?;

		Out.push(Policy_Surface {
			Surface,
			Effect,
			Strategy,
			Skip,
			Reason,
			Channel,
		});
	}

	Ok(Out)
}

/// Reads an optional string field from a policy entry, rejecting non-strings.
fn Optional_String(
	Object:&serde_json::Map<String, serde_json::Value>,

	Key:&str,

	Index:usize,
) -> Result<String, String> {
	match Object.get(Key) {
		Some(Value) => {
			Value.as_str().map(str::to_string).ok_or_else(|| {
				format!(
					"Policy_Invalid: surfaces[{Index}].{Key} is not a string"
				)
			})
		},

		None => Ok(String::new()),
	}
}

/// Resolves the policy path: explicit when given, otherwise
/// `<WaterDir>/policy.json`.
pub fn Policy_Path(WaterDir:&Path, Explicit:Option<&Path>) -> PathBuf {
	match Explicit {
		Some(Path) => Path.to_path_buf(),

		None => WaterDir.join("policy.json"),
	}
}

/// Reads and validates the policy file, refusing a missing file with
/// `Policy_Missing`.
pub fn Read_Policy(
	WaterDir:&Path,

	Explicit:Option<&Path>,
) -> Result<Vec<Policy_Surface>, String> {
	let Path = Policy_Path(WaterDir, Explicit);

	let Text = WaterCore::File::Read(&Path)
		.map_err(|_| "Policy_Missing".to_string())?;

	Parse_Policy(&Text)
}

/// Whether a surface is excluded from execution: Skip strategy, legacy Skip
/// flag, or External effect (never invoked by the extension).
fn Is_Skip(Surface:&Policy_Surface) -> bool {
	Surface.Skip || Surface.Strategy == "Skip" || Surface.Effect == "External"
}

/// One strategy map entry: exact surface plus its policy classifications.
fn Entry(Surface:&Policy_Surface) -> serde_json::Value {
	serde_json::json!({
		"Channel": Surface.Channel,
		"Effect": Surface.Effect,
		"Reason": Surface.Reason,
		"Strategy": Surface.Strategy,
		"Surface": Surface.Surface,
	})
}

/// Renders the generated `FuzzSkip.json` value: per-strategy maps in policy
/// order. `FuzzSkip` (Skip or External) keeps full entries; `Fuzzable` (Fuzz)
/// stays a surface-name list for backwards compatibility; `Mock`
/// (Interactive) and `Sandbox` (Mutating) carry full entries.
pub fn Policy_Value(Surfaces:&[Policy_Surface]) -> serde_json::Value {
	let FuzzSkip:Vec<serde_json::Value> =
		Surfaces.iter().filter(|Each| Is_Skip(Each)).map(Entry).collect();

	let Fuzzable:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip(Each) && Each.Strategy == "Fuzz")
		.map(|Each| serde_json::Value::String(Each.Surface.clone()))
		.collect();

	let Mock:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip(Each) && Each.Strategy == "Mock")
		.map(Entry)
		.collect();

	let Sandbox:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Is_Skip(Each) && Each.Strategy == "Sandbox")
		.map(Entry)
		.collect();

	serde_json::json!({
		"FuzzSkip": FuzzSkip,
		"Fuzzable": Fuzzable,
		"Mock": Mock,
		"Sandbox": Sandbox,
	})
}

/// Writes the generated `FuzzSkip.json` beside `extension.js`.
pub fn Write_Policy_Data(
	Out:&Path,

	Surfaces:&[Policy_Surface],
) -> Result<(), String> {
	WaterCore::JSON::Write(&Out.join("FuzzSkip.json"), &Policy_Value(Surfaces))
}

/// Renders the generated `API.json` value: the first-overload parameter map
/// from `schema.json`'s `api` section, keyed `Namespace.Name`.
pub fn API_Value(Model:&WaterSchema::Schema::Model) -> serde_json::Value {
	let Map = WaterSchema::Schema::API_Params(Model);

	serde_json::to_value(Map).unwrap_or_else(|_| serde_json::json!({}))
}

/// Writes the generated `API.json` beside `extension.js` so the fuzzer can
/// synthesize typed arguments for `VSCodeAPI/<ns>/<method>` surfaces.
pub fn Write_API_Data(
	Out:&Path,

	Model:&WaterSchema::Schema::Model,
) -> Result<(), String> {
	WaterCore::JSON::Write(&Out.join("API.json"), &API_Value(Model))
}

/// Writes the base extension package into `Out` from `WaterDir`.
pub fn Fn(WaterDir:&Path, Out:&Path) -> Result<(), String> {
	Build_Base(WaterDir, None, Out)
}

/// Writes the base extension package using an explicit policy path.
pub fn With_Policy(
	WaterDir:&Path,

	Policy:&Path,

	Out:&Path,
) -> Result<(), String> {
	Build_Base(WaterDir, Some(Policy), Out)
}

/// Shared base package writer: dictionary copy, Rest-compiled `extension.js`,
/// generated `FuzzSkip.json`, and `package.json`.
fn Build_Base(
	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<(), String> {
	let Dictionary = WaterDir.join("dictionary.json");

	let Text = WaterCore::File::Read(&Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Surfaces = Read_Policy(WaterDir, Policy)?;

	WaterCore::File::Ensure(Out)?;

	WaterCore::File::Write(&Out.join("extension.js"), crate::Extension::Text)?;

	WaterCore::File::Write(&Out.join("dictionary.json"), &Text)?;

	Write_Policy_Data(Out, &Surfaces)?;

	WaterCore::JSON::Write(
		&Out.join("package.json"),
		&serde_json::json!({
			"activationEvents": ["*"],
			"contributes": {
				"commands": [
					{ "command": "waterProbe.fuzz", "title": "Water Probe: Fuzz surfaces" },
					{ "command": "waterProbe.find", "title": "Water Probe: Fuzzy find surfaces" },
					{ "command": "waterProbe.ui", "title": "Water Probe: Drive UI surfaces" }
				]
			},
			"description": "Procedural reverse probe: fuzzes the declared VS Code surface",
			"displayName": "Water Probe",
			"engines": { "vscode": "^1.80.0" },
			"main": "./extension.js",
			"name": "water-probe",
			"publisher": "water",
			"version": "0.1.0"
		}),
	)?;

	Ok(())
}

/// Schema-driven synthetic extension package generation.
pub mod Synthetic {
	use std::path::Path;

	use WaterSchema::Schema::Model;

	/// Reads `Schema` (`schema.json`), then writes the synthetic extension
	/// package into `Out` using `Dictionary` for the fuzzer surface list. The
	/// policy is read from `Dictionary`'s parent directory
	/// (`<WaterDir>/policy.json`).
	pub fn Fn(
		Schema:&Path,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

		Build_From(Schema, Dictionary, WaterDir, None, Out)
	}

	/// Reads `Schema` (`schema.json`) and writes the synthetic extension
	/// package from `WaterDir` (`dictionary.json` and `policy.json`), or from
	/// the explicit `Policy` path when given.
	pub fn With_WaterDir(
		Schema:&Path,

		WaterDir:&Path,

		Policy:Option<&Path>,

		Out:&Path,
	) -> Result<usize, String> {
		let Dictionary = WaterDir.join("dictionary.json");

		Build_From(Schema, &Dictionary, WaterDir, Policy, Out)
	}

	/// Shared schema-read then synthetic-package writer.
	fn Build_From(
		Schema:&Path,

		Dictionary:&Path,

		WaterDir:&Path,

		Policy:Option<&Path>,

		Out:&Path,
	) -> Result<usize, String> {
		if !Schema.is_file() {
			return Err("Schema_Missing".to_string());
		}

		let Value = WaterSchema::JSON::Read(Schema)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		let Model:Model = serde_json::from_value(Value)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		crate::Synthetic::With_Policy(&Model, Dictionary, WaterDir, Policy, Out)
	}

	/// Writes the synthetic extension package directly from a parsed model.
	pub fn From_Model(
		Model:&Model,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

		crate::Synthetic::With_Policy(Model, Dictionary, WaterDir, None, Out)
	}
}
