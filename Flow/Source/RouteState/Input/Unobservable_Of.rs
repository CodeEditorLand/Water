//! # Flow::RouteState::Input::Unobservable_Of: Unobservable_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Unobservable_Of` of `Flow::RouteState`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::RouteState::State::Enum as State;
use crate::RouteState::Switch::State_Name::Fn as State_Name;
use crate::RouteState::Switch::State_Parse::Fn as State_Parse;
use crate::RouteState::Switch::Emits_Product::Fn as Emits_Product;
use crate::RouteState::Switch::Promote::Fn as Promote;
use crate::RouteState::Switch::Demote::Fn as Demote;
use crate::RouteState::Input::Policy_Row::Struct as Policy_Row;
use crate::RouteState::Input::Corroboration_Row::Struct as Corroboration_Row;
use crate::RouteState::Input::Target_Dir::Fn as Target_Dir;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;
use crate::RouteState::Input::Policy_Of::Fn as Policy_Of;
use crate::RouteState::Input::Corroboration_Of::Fn as Corroboration_Of;
use crate::RouteState::Input::Routes_Of::Fn as Routes_Of;
use crate::RouteState::Existing::Existing_Promoted_Row::Struct as Existing_Promoted_Row;
use crate::RouteState::Existing::Existing_Ledger::Struct as Existing_Ledger;
use crate::RouteState::Existing::Existing_Of::Fn as Existing_Of;
use crate::RouteState::Check::Fn as Check;

pub(in crate::RouteState) fn Fn(
	Target:&Path,
) -> Result<(BBTreeMap<String, String>, bool), String> {
	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Unobservable.json");

	if !Path.is_file() {
		return Ok((Out, false));
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState refused: Unobservable_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"RouteState refused: {}: expected an array of unobservable rows",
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
						"RouteState refused: {}: unobservable row {} missing \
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
						"RouteState refused: {}: unobservable row {} missing \
					 non-empty string `Witness`",
						Path.display(),
						Index
					)
				})?
				.to_string(),
		);
	}

	Ok((Out, true))
}
