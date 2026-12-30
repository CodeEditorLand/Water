//! # Parity::Parity::UI::Scenarios::Scenarios_Of: Scenarios Of
//!
//! ## Contract
//!
//! - Leaf `Scenarios_Of` of `Parity::Parity::UI::Scenarios`; the parent router
//!   contract applies.

/// Loads generated scenarios from `UI.json`, `UIScenarios.json` or a package's
/// `contributes` (`commands`, `menus`, `views`).
pub(in crate::Parity::Comparison::UI) fn Fn(
	WaterDir:&Path,

	Events:&Value,
) -> Result<(String, Vec<Value>), String> {

	for Candidate in [
		WaterDir.join("UI.json"),

		WaterDir.join("UIScenarios.json"),

		WaterDir.join("Harness").join("Extension").join("UIScenarios.json"),

		WaterDir.join("Harness").join("UIScenarios.json"),
	] {
		if Candidate.is_file() {
			let Value = Hosted::JSON::Read::Fn(&Candidate)
				.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

			let Items = Value
				.get("scenarios")
				.and_then(Value::as_array)
				.cloned()
				.ok_or_else(|| {
					format!(
						"{}: missing array `scenarios`",

						Candidate.display()
					)
				})?;

			return Ok((Slashed::Fn(&Candidate), Items));
		}
	}

	let mut Packages:Vec<PathBuf> = vec![
		WaterDir.join("package.json"),

		WaterDir.join("Harness").join("Extension").join("package.json"),

		WaterDir.join("Harness").join("package.json"),
	];

	if let Some(ServerRoot) = Events
		.get("serverRoot")
		.and_then(Value::as_str)
		.filter(|Item| !Item.is_empty())

	{
		Packages.push(
			Path::new(ServerRoot)
				.join("extensions")
				.join("water-probe")
				.join("package.json"),
		);
	}

	for Candidate in Packages {
		if !Candidate.is_file() {
			continue;
		}

		let Value = Hosted::JSON::Read::Fn(&Candidate)
			.map_err(|Error| format!("{}: {Error}", Candidate.display()))?;

		return Ok((
			Slashed::Fn(&Candidate),

			Scenarios_From_Package::Fn(&Value),
		));
	}

	Ok(("none".to_string(), Vec::new()))
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Scenarios_From_Package, Slashed};
