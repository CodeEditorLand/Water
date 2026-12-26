//! # Flow::RouteState::Input::Unobservable_Of: Unobservable_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Unobservable_Of` of `Flow::RouteState`; the parent router
//!   contract applies.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::RouteState::{
	Check::Fn as Check,
	Existing::{
		Existing_Ledger::Struct as Existing_Ledger,
		Existing_Of::Fn as Existing_Of,
		Existing_Promoted_Row::Struct as Existing_Promoted_Row,
	},
	Input::{
		Corroboration_Of::Fn as Corroboration_Of,
		Corroboration_Row::Struct as Corroboration_Row,
		Policy_Of::Fn as Policy_Of,
		Policy_Row::Struct as Policy_Row,
		Routes_Of::Fn as Routes_Of,
		Strings_Of::Fn as Strings_Of,
		Target_Dir::Fn as Target_Dir,
	},
	State::Enum as State,
	Switch::{
		Demote::Fn as Demote,
		Emits_Product::Fn as Emits_Product,
		Promote::Fn as Promote,
		State_Name::Fn as State_Name,
		State_Parse::Fn as State_Parse,
	},
};
