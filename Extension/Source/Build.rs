//! # Extension::Build: write the extension package
//!
//! ## What this is
//!
//! Writes a runnable VS Code extension folder: `extension.js` (the compiled
//! `Extension.ts`), `package.json` (generated: name `water-probe`, main
//! `extension.js`, activation `*`, commands `waterProbe.fuzz`,
//! `waterProbe.find` and `waterProbe.ui`, engines vscode), `dictionary.json`
//! (copied from the Water directory; the extension reads it to fuzz the
//! declared surfaces) and `FuzzSkip.json` (generated from
//! `<WaterDir>/policy.json`: the skip entries with reasons and the fuzzable
//! surface list loaded by `Extension.ts` at activation).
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

	/// Policy effect classification.
	pub Effect:String,

	/// Whether the fuzzer must skip this surface.
	pub Skip:bool,

	/// Human-readable skip reason (empty for fuzzable surfaces).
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

		let Skip = match Object.get("Skip") {
			Some(Value) => {
				Value.as_bool().ok_or_else(|| {
					format!(
						"Policy_Invalid: surfaces[{Index}].Skip is not a \
						 boolean"
					)
				})?
			},

			None => false,
		};

		let Reason = Optional_String(Object, "Reason", Index)?;

		let Channel = Optional_String(Object, "Channel", Index)?;

		Out.push(Policy_Surface { Surface, Effect, Skip, Reason, Channel });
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

/// Renders the generated `FuzzSkip.json` value: skip entries with reasons and
/// the fuzzable surface list, both in policy order.
pub fn Policy_Value(Surfaces:&[Policy_Surface]) -> serde_json::Value {
	let FuzzSkip:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| Each.Skip)
		.map(|Each| {
			serde_json::json!({
				"Channel": Each.Channel,
				"Effect": Each.Effect,
				"Reason": Each.Reason,
				"Surface": Each.Surface,
			})
		})
		.collect();

	let Fuzzable:Vec<serde_json::Value> = Surfaces
		.iter()
		.filter(|Each| !Each.Skip)
		.map(|Each| serde_json::Value::String(Each.Surface.clone()))
		.collect();

	serde_json::json!({
		"FuzzSkip": FuzzSkip,
		"Fuzzable": Fuzzable,
	})
}

/// Writes the generated `FuzzSkip.json` beside `extension.js`.
pub fn Write_Policy_Data(
	Out:&Path,

	Surfaces:&[Policy_Surface],
) -> Result<(), String> {
	WaterCore::JSON::Write(&Out.join("FuzzSkip.json"), &Policy_Value(Surfaces))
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
