//! # Emit::Cocoon::Protocol::Read_Policy: Reads `Policy.json` and returns the `Reason`/`Evidence` witness per surface
//!
//! ## Contract
//!
//! - Leaf `Protocol::Read_Policy` of `Emit::Cocoon`; the parent router contract applies.

/// Reads `Policy.json` and returns the `Reason`/`Evidence` witness per surface.
pub(crate) fn Fn(
	WaterDir:&Path,

	Surfaces:&BBTreeSet<String>,
) -> Result<Vec<String>, String> {
	let Value = Read_Json(WaterDir, "Policy.json", "Policy")?;

	let Rows = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "Policy_Invalid:surfaces".to_string())?;

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		let Surface = Text_Field(Row, "Surface", "Policy")?;

		if !Surfaces.contains(&Surface) {
			continue;
		}

		let Reason = Text_Field(Row, "Reason", "Policy")?;

		let Witness = Row
			.get("Witness")
			.and_then(Value::as_array)
			.filter(|Items| !Items.is_empty())
			.ok_or_else(|| format!("Policy_Invalid:witness:{}", Surface))?;

		let Evidence = Row
			.get("Evidence")
			.and_then(Value::as_array)
			.filter(|Items| !Items.is_empty())
			.ok_or_else(|| format!("Policy_Invalid:evidence:{}", Surface))?;

		if Reason.trim().is_empty() {
			return Err(format!("Policy_Invalid:reason:{}", Surface));
		}

		let _ = (Witness, Evidence);

		Seen.insert(Surface);
	}

	for Surface in Surfaces.iter() {
		if !Seen.contains(Surface) {
			return Err(format!("Policy_Missing:{}", Surface));
		}
	}

	Ok(Seen.into_iter().collect())
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Protocol::Read_Json::Fn as Read_Json;
use crate::Cocoon::Protocol::Text_Field::Fn as Text_Field;
