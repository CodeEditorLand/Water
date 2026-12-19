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
//! ## What it refuses
//!
//! - A missing dictionary: `Dictionary_Missing`.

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
