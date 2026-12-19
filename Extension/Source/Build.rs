//! # Extension::Build: write the extension package
//!
//! ## What this is
//!
//! Writes a runnable VS Code extension folder: `extension.js` (the compiled
//! `Extension.ts`), `package.json` (generated: name `water-probe`, main
//! `extension.js`, activation `*`, commands `waterProbe.fuzz` and
//! `waterProbe.find`, engines vscode) and `dictionary.json` (copied from the
//! Water directory; the extension reads it to fuzz the declared surfaces).
//!
//! ## What it refuses
//!
//! - A missing dictionary: `Dictionary_Missing`.

/// Writes the extension package into `Out`.
pub fn Fn(
	Dictionary:&std::path::Path,

	Out:&std::path::Path,
) -> Result<(), String> {
	let Text = std::fs::read_to_string(Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	std::fs::create_dir_all(Out).map_err(|Error| Error.to_string())?;

	std::fs::write(Out.join("extension.js"), crate::Extension::Text)
		.map_err(|Error| Error.to_string())?;

	std::fs::write(Out.join("dictionary.json"), Text)
		.map_err(|Error| Error.to_string())?;

	std::fs::write(
		Out.join("package.json"),

		serde_json::to_string_pretty(&serde_json::json!({
		"activationEvents": ["*"],
		"contributes": {
			"commands": [
				{ "command": "waterProbe.fuzz", "title": "Water Probe: Fuzz surfaces" },
				{ "command": "waterProbe.find", "title": "Water Probe: Fuzzy find surfaces" }
			]
		},
		"description": "Procedural reverse probe: fuzzes the declared VS Code surface",
		"displayName": "Water Probe",
		"engines": { "vscode": "^1.80.0" },
		"main": "./extension.js",
		"name": "water-probe",
		"publisher": "water",
		"version": "0.1.0"
	})).unwrap_or_default(),
	)
	.map_err(|Error| Error.to_string())?;

	Ok(())
}
