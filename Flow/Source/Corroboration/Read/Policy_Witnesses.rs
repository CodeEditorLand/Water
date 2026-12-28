//! # Flow::Corroboration::Read::Policy_Witnesses: Policy_Witnesses
//!
//! ## Contract
//!
//! - Leaf `Read::Policy_Witnesses` of `Flow::Corroboration`; the parent router
//!   contract applies.

pub(in crate::Corroboration) fn Fn(
	Target:&Path,
) -> Result<BBTreeMap<String, String>, String> {

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Policy.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Corroboration refused: Policy_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.get("surfaces").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	for Row in Rows {
		let Some(Surface) = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())

		else {
			continue;
		};

		if let Some(Witness) = Witness_Of(Row) {
			Out.insert(Surface.to_string(), Witness);
		}
	}

	Ok(Out)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::{
	Corroboration::{
		Read::{
			Oracle_Surfaces::Fn as Oracle_Surfaces,
			Probe_Ports::Fn as Probe_Ports,
			Replay_Surfaces::Fn as Replay_Surfaces,
			Unobservable_Witnesses::Fn as Unobservable_Witnesses,
		},
		Row::Struct as Row,
		Rows_Of::Fn as Rows_Of,
		Target::{
			Normalize_Oracle::Fn as Normalize_Oracle,
			Target_Dir::Fn as Target_Dir,
			Witness_Of::Fn as Witness_Of,
		},
	},
	RouteState::Input::Strings_Of::Fn as Strings_Of,
};
