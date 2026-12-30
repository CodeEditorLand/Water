//! # LibraryExtension::Build::Package::Build_Base: Build Base
//!
//! ## Contract
//!
//! - Leaf `Build_Base` of `LibraryExtension::Build::Package`; the parent router
//!   contract applies.

/// Shared base package writer: dictionary copy, Rest-compiled `extension.js`,
/// generated `FuzzSkip.json`, and `package.json`.
pub(in crate::Build) fn Fn(
	WaterDir:&Path,

	Policy:Option<&Path>,

	Out:&Path,
) -> Result<(), String> {

	let Dictionary = WaterDir.join("Dictionary.json");

	let Text = Hosted::File::Read::Fn(&Dictionary)
		.map_err(|_| "Dictionary_Missing".to_string())?;

	let Surfaces = Read_Policy::Fn(WaterDir, Policy)?;

	Hosted::File::Ensure::Fn(Out)?;

	Eliminate::Stage::Emit::Write(
		&Out.join("extension.js"),

		crate::Extension::Text,

		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	Eliminate::Stage::Emit::Write(
		&Out.join("Dictionary.json"),

		&Text,

		crate::Producer,
	)
	.map_err(|Each| Each.to_string())?;

	Copy_Table::Fn(WaterDir, Out)?;

	Copy_UI::Fn(WaterDir, Out)?;

	Write_Policy_Data::Fn(Out, &Surfaces)?;

	Hosted::JSON::Write::Fn(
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
			"version": "0.0.1"
		}),
	)?;

	Ok(())
}

use std::path::{Path, PathBuf};

use super::{Copy_Table, Copy_UI};

use crate::Build::Policy::{Read_Policy, Write_Policy_Data};
