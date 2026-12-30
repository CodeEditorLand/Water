//! # Parity::Parity::Differential::Input::Policy_Of: Policy Of
//!
//! ## Contract
//!
//! - Leaf `Policy_Of` of `Parity::Parity::Differential::Input`; the parent
//!   router contract applies.

/// Reads policy strategy/effect counts when `Policy.json` is present.
pub(in crate::Parity::Comparison::Differential) fn Fn(
	WaterDir:&Path,
) -> Result<Value, String> {

	let Path = WaterDir.join("Policy.json");

	if !Path.is_file() {
		return Ok(json!({
			"effects": {},
			"present": false,
			"strategies": {},
			"surfaces": 0,
		}));
	}

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Value = Hosted::JSON::Parse::Fn(&Text)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	let Surfaces =
		Value.get("surfaces").and_then(Value::as_array).cloned().ok_or_else(
			|| format!("{}: missing array `surfaces`", Path.display()),
		)?;

	let mut Strategies:BBTreeMap<String, u64> = BBTreeMap::new();

	let mut Effects:BBTreeMap<String, u64> = BBTreeMap::new();

	for Item in Surfaces.iter() {
		let Effect =
			Item.get("Effect").and_then(Value::as_str).unwrap_or("Unknown");

		*Strategies
			.entry(
				Item.get("Strategy")
					.and_then(Value::as_str)
					.unwrap_or("Unknown")
					.to_string(),
			)
			.or_default() += 1;

		*Effects.entry(Effect.to_string()).or_default() += 1;
	}

	Ok(json!({
		"effects": Effects,
		"present": true,
		"strategies": Strategies,
		"surfaces": Surfaces.len(),
	}))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};
