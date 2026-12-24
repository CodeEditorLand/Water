//! # Flow::Corroboration::Target::Witness_Of: Witness_Of
//!
//! ## Contract
//!
//! - Leaf `Target::Witness_Of` of `Flow::Corroboration`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Row::Struct as Row;
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Target::Normalize_Oracle::Fn as Normalize_Oracle;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;

pub(in crate::Corroboration) fn Fn(Row:&Value) -> Option<String> {
	if let Some(Reason) = Row
		.get("Reason")
		.and_then(|Item| Item.as_str())
		.map(str::trim)
		.filter(|Item| !Item.is_empty())
	{
		return Some(Reason.to_string());
	}

	Row.get("Evidence")
		.and_then(|Item| Item.as_array())
		.and_then(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str())
				.map(str::trim)
				.find(|Item| !Item.is_empty())
		})
		.map(String::from)
}
