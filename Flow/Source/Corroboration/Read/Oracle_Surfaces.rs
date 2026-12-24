//! # Flow::Corroboration::Read::Oracle_Surfaces: Oracle_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Read::Oracle_Surfaces` of `Flow::Corroboration`; the parent router contract applies.

pub(in crate::Corroboration) fn Fn(
	Target:&Path,

	Observed:&BBTreeSet<String>,
) -> Result<BBTreeSet<String>, String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Path = Target.join("OracleExecution.json");

	if !Path.is_file() {
		return Ok(Out);
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Corroboration refused: OracleExecution_Unreadable: {Error}")
	})?;

	let Some(Cases) = Value.get("cases").and_then(|Item| Item.as_array())
	else {
		return Ok(Out);
	};

	let mut Tokens:BBTreeSet<String> = BBTreeSet::new();

	for Case in Cases {
		if let Some(File) = Case.get("file").and_then(|Item| Item.as_str()) {
			let Leaf = File.rsplit('/').next().unwrap_or(File);

			Tokens.insert(Normalize_Oracle(
				Leaf.strip_suffix(".test.ts").unwrap_or(Leaf),
			));
		}

		if let Some(Suite) = Case.get("suite").and_then(|Item| Item.as_str()) {
			Tokens.insert(Normalize_Oracle(Suite));
		}
	}

	for Surface in Observed.iter() {
		if Tokens.contains(&Normalize_Oracle(
			Surface.rsplit('/').next().unwrap_or(Surface.as_str()),
		)) {
			Out.insert(Surface.clone());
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
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;
