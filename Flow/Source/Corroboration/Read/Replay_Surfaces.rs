//! # Flow::Corroboration::Read::Replay_Surfaces: Replay_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Read::Replay_Surfaces` of `Flow::Corroboration`; the parent router contract applies.

pub(in crate::Corroboration) fn Fn(Target:&Path) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = Target.join("Replay.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Corroboration refused: Replay_Unreadable: {Error}")
	})?;

	let Some(Diffs) = Value.get("diffs").and_then(|Item| Item.as_array())
	else {
		return Ok(Out);
	};

	for Diff in Diffs {
		if let Some(Surface) = Diff
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
		{
			Out.insert(Surface.to_string());
		}
	}

	Ok(Out)
}

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Row::Struct as Row;
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Target::Witness_Of::Fn as Witness_Of;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Target::Normalize_Oracle::Fn as Normalize_Oracle;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;
