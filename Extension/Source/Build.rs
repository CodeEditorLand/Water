//! # Extension::Build: write the extension package
//!
//! ## What this is
//!
//! Writes a runnable VS Code extension folder: `extension.js` (the compiled
//! `Extension.ts`), `package.json` (generated: name `water-probe`, main
//! `extension.js`, activation `*`, commands `waterProbe.fuzz`,
//! `waterProbe.find` and `waterProbe.ui`, engines vscode) and
//! `dictionary.json` (copied from the Water directory; the extension reads it
//! to fuzz the declared surfaces).
//!
//! `Build::Synthetic::Fn` additionally reads `schema.json` (`WaterSchema::Model`)
//! and delegates to `Extension::Synthetic`, generating contributes and call
//! sites for every exact `languages.register*Provider` schema method.
//!
//! ## What it refuses
//!
//! - A missing dictionary: `Dictionary_Missing`.
//! - A missing or invalid schema (synthetic path): `Schema_Missing` /
//!   `Schema_Invalid`.

/// Writes the extension package into `Out`.
pub fn Fn(
	Dictionary:&std::path::Path,

	Out:&std::path::Path,
) -> Result<(), String> {
	let Text = WaterCore::File::Read(Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	WaterCore::File::Ensure(Out)?;

	WaterCore::File::Write(&Out.join("extension.js"), crate::Extension::Text)?;

	WaterCore::File::Write(&Out.join("dictionary.json"), &Text)?;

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
	/// package into `Out` using `Dictionary` for the fuzzer surface list.
	pub fn Fn(
		Schema:&Path,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		if !Schema.is_file() {
			return Err("Schema_Missing".to_string());
		}

		let Value = WaterSchema::JSON::Read(Schema)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		let Model:Model = serde_json::from_value(Value)
			.map_err(|Error| format!("Schema_Invalid: {Error}"))?;

		From_Model(&Model, Dictionary, Out)
	}

	/// Writes the synthetic extension package directly from a parsed model.
	pub fn From_Model(
		Model:&Model,

		Dictionary:&Path,

		Out:&Path,
	) -> Result<usize, String> {
		crate::Synthetic::Fn(Model, Dictionary, Out)
	}
}
