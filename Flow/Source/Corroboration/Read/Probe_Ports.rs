//! # Flow::Corroboration::Read::Probe_Ports: Probe_Ports
//!
//! ## Contract
//!
//! - Leaf `Read::Probe_Ports` of `Flow::Corroboration`; the parent router
//!   contract applies.

pub(in crate::Corroboration) fn Fn(
	Target:&Path,
) -> Result<BBTreeSet<String>, String> {

	let Events_Path = Core::Input::Events::Events::Fn(Target)
		.map_err(|Error| format!("Corroboration refused: {Error}"))?;

	let Value = Hosted::JSON::Read::Fn(&Events_Path).map_err(|Error| {
		format!(
			"Corroboration refused: Events_Unreadable: {}: {Error}",

			Events_Path.display()
		)
	})?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Some(Events) = Value.get("events").and_then(|Item| Item.as_array())

	else {
		return Ok(Out);
	};

	for Event in Events {
		if let Some(Port) = Event
			.get("Port")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())

		{
			Out.insert(Port.to_string());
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
			Policy_Witnesses::Fn as Policy_Witnesses,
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
