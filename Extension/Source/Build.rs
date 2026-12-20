//! # Extension::Build: write the extension package
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path, Out:&Path) -> Result<(), String>` and
//!   `With_Policy(WaterDir:&Path, Policy:&Path, Out:&Path) -> Result<(),
//!   String>`: write the base package into `Out`: `extension.js` from
//!   `Extension::Text`, `Dictionary.json` copied from `WaterDir`,
//!   `UIScenarios.json` copied from `WaterDir/UI.json` when present,
//!   `FuzzSkip.json` from the policy, and `package.json` (name `water-probe`,
//!   main `./extension.js`, activation `*`, commands `waterProbe.fuzz`,
//!   `waterProbe.find`, `waterProbe.ui`, engines vscode `^1.80.0`).
//! - `Copy_UI(WaterDir:&Path, Out:&Path) -> Result<(), String>`: copies
//!   `WaterDir/UI.json` to `Out/UIScenarios.json` when the source exists, so
//!   the extension driver consumes the generated scenario table.
//! - `Parse_Policy(Text:&str) -> Result<Vec<Policy_Surface>, String>`: reads
//!   the `surfaces` array; `Surface` is required and non-empty, `Effect`,
//!   `Reason` and `Channel` are optional strings, `Strategy` must be `Fuzz`,
//!   `Mock`, `Sandbox` or `Skip` (derived from the legacy `Skip` flag when
//!   absent), and `Skip` is the legacy flag or a `Skip` strategy.
//! - `Policy_Value(Surfaces:&[Policy_Surface]) -> serde_json::Value`: renders
//!   `FuzzSkip` (Skip or External full entries), `Fuzzable` (Fuzz surface
//!   names), `Mock` (Mock entries) and `Sandbox` (Sandbox entries), in policy
//!   order.
//! - `API_Value(Model:&Schema::Schema::Model) -> serde_json::Value`: the
//!   first-overload parameter map from `Schema::Schema::API_Params`, keyed
//!   `Namespace.Name`; `Write_API_Data` writes it as `API.json`.
//! - `Synthetic::Fn(Schema:&Path, Dictionary:&Path, Out:&Path)` and
//!   `Synthetic::With_WaterDir(Schema:&Path, WaterDir:&Path,
//!   Policy:Option<&Path>, Out:&Path)` read `Schema.json` into
//!   `Schema::Schema::Model` and delegate to `Extension::Synthetic`, returning
//!   the number of schema method call sites; `Synthetic::From_Model` skips the
//!   file read. The synthetic package also carries `UIScenarios.json` copied
//!   from `WaterDir/UI.json` when present.
//! - `MUST` write `FuzzSkip.json` and `package.json` on every path and
//!   `API.json` on the synthetic path only (mechanism: `Write_API_Data` is
//!   called only by `Extension::Synthetic::With_Policy`).
//! - Refuses a missing dictionary (`Dictionary_Missing`), a missing policy
//!   (`Policy_Missing`), a malformed policy (`Policy_Invalid: <reason>`), a
//!   missing schema (`Schema_Missing`) and an invalid schema (`Schema_Invalid:
//!   <reason>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate that policy surfaces exist in the dictionary.
//! - Does not validate `Effect` values; any string is accepted.
//! - `API_Value` falls back to `{}` when the parameter map cannot serialize.
//! - `Synthetic::Fn` and `Synthetic::From_Model` take `<WaterDir>` from
//!   `Dictionary.json`'s parent, falling back to `.` when it has none.

use std::path::{Path, PathBuf};

/// One surface row read from `Policy.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy_Surface {
	/// Exact dictionary surface (Port) name.
	pub Surface:String,

	/// Policy effect classification (`Pure`, `Read`, `Notify`, `Interactive`,
	/// `Mutating`, `External`); not validated by `Parse_Policy`.
	pub Effect:String,

	/// Policy strategy classification (`Fuzz`, `Mock`, `Sandbox`, `Skip`).
	pub Strategy:String,

	/// Whether the policy marks the surface skip: the legacy `Skip` flag or a
	/// `Skip` strategy.
	pub Skip:bool,

	/// Human-readable reason (empty for fuzzable surfaces).
	pub Reason:String,

	/// Policy channel classification.
	pub Channel:String,
}

/// Parses `Policy.json` text into validated surface rows.
///
/// # Errors
///
/// Returns `Policy_Invalid: <reason>` when the text is not JSON, the
/// `surfaces` array is missing, an entry is not an object, `Surface` is
/// missing or empty, a field has the wrong type, or `Strategy` is not one of
/// `Fuzz`, `Mock`, `Sandbox`, `Skip`.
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
/// `<WaterDir>/Policy.json`.
pub fn Policy_Path(WaterDir:&Path, Explicit:Option<&Path>) -> PathBuf {
	match Explicit {
		Some(Path) => Path.to_path_buf(),

		None => WaterDir.join("Policy.json"),
	}
}

/// Reads and validates the policy file, refusing a missing file with
/// `Policy_Missing`.
///
/// # Errors
///
/// Returns `Policy_Missing` when the file cannot be read, or the
/// `Policy_Invalid: <reason>` error of `Parse_Policy`.
pub fn Read_Policy(
	WaterDir:&Path,

	Explicit:Option<&Path>,
) -> Result<Vec<Policy_Surface>, String> {
	let Path = Policy_Path(WaterDir, Explicit);

	let Text =
		Hosted::File::Read(&Path).map_err(|_| "Policy_Missing".to_string())?;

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
///
/// # Errors
///
/// Returns the write error of `Hosted::JSON::Write`.
pub fn Write_Policy_Data(
	Out:&Path,

	Surfaces:&[Policy_Surface],
) -> Result<(), String> {
	Hosted::JSON::Write(&Out.join("FuzzSkip.json"), &Policy_Value(Surfaces))
}

/// Renders the generated `API.json` value: the first-overload parameter map
/// from `Schema.json`'s `api` section, keyed `Namespace.Name`.
pub fn API_Value(Model:&Schema::Schema::Model) -> serde_json::Value {
	let Map = Schema::Schema::API_Params(Model);

	serde_json::to_value(Map).unwrap_or_else(|_| serde_json::json!({}))
}

/// Writes the generated `API.json` beside `extension.js` so the fuzzer can
/// synthesize typed arguments for `VSCodeAPI/<ns>/<method>` surfaces.
///
/// # Errors
///
/// Returns the write error of `Hosted::JSON::Write`.
pub fn Write_API_Data(
	Out:&Path,

	Model:&Schema::Schema::Model,
) -> Result<(), String> {
	Hosted::JSON::Write(&Out.join("API.json"), &API_Value(Model))
}

/// Writes the base extension package into `Out` from `WaterDir`.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a file/directory write error.
pub fn Fn(WaterDir:&Path, Out:&Path) -> Result<(), String> {
	Build_Base(WaterDir, None, Out)
}

/// Writes the base extension package using an explicit policy path.
///
/// # Errors
///
/// Returns `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
/// or a file/directory write error.
pub fn With_Policy(
	WaterDir:&Path,

	Policy:&Path,

	Out:&Path,
) -> Result<(), String> {
	Build_Base(WaterDir, Some(Policy), Out)
}

/// Copies the shared `SurfaceTable.json` and `SurfaceTable.ts` beside
/// `extension.js` when present in `WaterDir`.
///
/// # Errors
///
/// Returns the copy error of `Hosted::File::Copy`.
pub fn Copy_Table(WaterDir:&Path, Out:&Path) -> Result<(), String> {
	for Name in ["SurfaceTable.json", "SurfaceTable.ts"] {
		let From = WaterDir.join(Name);

		if From.is_file() {
			Hosted::File::Copy(&From, &Out.join(Name))?;
		}
	}

	Ok(())
}

/// Copies the generated `WaterDir/UI.json` scenario table to
/// `Out/UIScenarios.json` when present.
///
/// # Errors
///
/// Returns the copy error of `Hosted::File::Copy`.
pub fn Copy_UI(WaterDir:&Path, Out:&Path) -> Result<(), String> {
	let From = WaterDir.join("UI.json");

	if From.is_file() {
		Hosted::File::Copy(&From, &Out.join("UIScenarios.json"))?;
	}

	Ok(())
}

/// Shared base package writer: dictionary copy, Rest-compiled `extension.js`,
/// generated `FuzzSkip.json`, and `package.json`.
fn Build_Base(
	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<(), String> {
	let Dictionary = WaterDir.join("Dictionary.json");

	let Text = Hosted::File::Read(&Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Surfaces = Read_Policy(WaterDir, Policy)?;

	Hosted::File::Ensure(Out)?;

	Eliminate::Emit::Fn(
		&Out.join("extension.js"),
		crate::Extension::Text,
		&Eliminate::Options::Struct::Default(),
		"Water Extension",
	)
	.map_err(|Each| Each.to_string())?;

	Eliminate::Emit::Fn(
		&Out.join("Dictionary.json"),
		&Text,
		&Eliminate::Options::Struct::Default(),
		"Water Extension",
	)
	.map_err(|Each| Each.to_string())?;

	Copy_Table(WaterDir, Out)?;

	Copy_UI(WaterDir, Out)?;

	Write_Policy_Data(Out, &Surfaces)?;

	Hosted::JSON::Write(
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

	use Schema::Schema::Model;

	/// Reads `Schema` (`Schema.json`), then writes the synthetic extension
	/// package into `Out` using `Dictionary` for the fuzzer surface list. The
	/// policy is read from `Dictionary`'s parent directory
	/// (`<WaterDir>/Policy.json`).
	///
	/// # Errors
	///
	/// Returns `Schema_Missing`, `Schema_Invalid: <reason>`,
	/// `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
	/// `Schema_Has_No_Languages_Methods`, a method-signature parse error, or a
	/// write error.
	pub fn Fn(
		Schema:&Path,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

		Build_From(Schema, Dictionary, WaterDir, None, Out)
	}

	/// Reads `Schema` (`Schema.json`) and writes the synthetic extension
	/// package from `WaterDir` (`Dictionary.json` and `Policy.json`), or from
	/// the explicit `Policy` path when given.
	///
	/// # Errors
	///
	/// Returns `Schema_Missing`, `Schema_Invalid: <reason>`,
	/// `Dictionary_Missing`, `Policy_Missing`, `Policy_Invalid: <reason>`,
	/// `Schema_Has_No_Languages_Methods`, a method-signature parse error, or a
	/// write error.
	pub fn With_WaterDir(
		Schema:&Path,

		WaterDir:&Path,

		Policy:Option<&Path>,

		Out:&Path,
	) -> Result<usize, String> {
		let Dictionary = WaterDir.join("Dictionary.json");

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

		let Value = Hosted::JSON::Read(Schema)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		let Model:Model = serde_json::from_value(Value)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		crate::Synthetic::With_Policy(&Model, Dictionary, WaterDir, Policy, Out)
	}

	/// Writes the synthetic extension package directly from a parsed model.
	///
	/// # Errors
	///
	/// Returns `Dictionary_Missing`, `Policy_Missing`,
	/// `Policy_Invalid: <reason>`, `Schema_Has_No_Languages_Methods`, a
	/// method-signature parse error, or a write error.
	pub fn From_Model(
		Model:&Model,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		let WaterDir = Dictionary.parent().unwrap_or(Path::new("."));

		crate::Synthetic::With_Policy(Model, Dictionary, WaterDir, None, Out)
	}
}