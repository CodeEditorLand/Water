//! # Flow::Corroboration::Read::Unobservable_Witnesses: Unobservable_Witnesses
//!
//! ## Contract
//!
//! - Leaf `Read::Unobservable_Witnesses` of `Flow::Corroboration`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Row::Struct as Row;
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Target::Witness_Of::Fn as Witness_Of;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Target::Normalize_Oracle::Fn as Normalize_Oracle;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;

pub(in crate::Corroboration) fn Fn(
	Target:&Path,
) -> Result<BBTreeMap<String, String>, String> {
	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Unobservable.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Corroboration refused: Unobservable_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"Corroboration refused: {}: expected an array of unobservable rows",
			Path.display()
		));
	};

	for (Index, Row) in Rows.iter().enumerate() {
		Out.insert(
			Row.get("Surface")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())
				.ok_or_else(|| {
					format!(
						"Corroboration refused: {}: unobservable row {} missing \
					 non-empty string `Surface`",
						Path.display(),
						Index
					)
				})?
				.to_string(),
			Row.get("Witness")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())
				.ok_or_else(|| {
					format!(
						"Corroboration refused: {}: unobservable row {} missing \
					 non-empty string `Witness`",
						Path.display(),
						Index
					)
				})?
				.to_string(),
		);
	}

	Ok(Out)
}
