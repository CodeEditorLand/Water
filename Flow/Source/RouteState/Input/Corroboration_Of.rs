//! # Flow::RouteState::Input::Corroboration_Of: Corroboration_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Corroboration_Of` of `Flow::RouteState`; the parent router contract applies.

pub(in crate::RouteState) fn Fn(
	WaterDir:&Path,

	Target:&Path,
) -> Result<(BBTreeMap<String, Corroboration_Row>, bool), String> {
	let mut Out:BBTreeMap<String, Corroboration_Row> = BBTreeMap::new();

	let Target_Path = Target.join("Corroboration.json");

	let Water_Path = WaterDir.join("Corroboration.json");

	let Path = if Target_Path.is_file() {
		Target_Path
	} else if Water_Path.is_file() {
		Water_Path
	} else {
		return Ok((Out, false));
	};

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState refused: Corroboration_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"RouteState refused: {}: expected an array of corroboration rows",
			Path.display()
		));
	};

	for (Index, Row) in Rows.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"RouteState refused: {}: corroboration row {} missing \
					 non-empty string `Surface`",
					Path.display(),
					Index
				)
			})?;

		let Some(Source_Rows) =
			Row.get("Sources").and_then(|Item| Item.as_array())
		else {
			return Err(format!(
				"RouteState refused: {}: corroboration row {} missing array \
				 `Sources`",
				Path.display(),
				Index
			));
		};

		let mut Sources:BBTreeSet<String> = BBTreeSet::new();

		for Source in Source_Rows {
			Sources.insert(
				Source
					.as_str()
					.filter(|Item| !Item.trim().is_empty())
					.ok_or_else(|| {
						format!(
							"RouteState refused: {}: corroboration row {} \
						 `Sources` must contain non-empty strings",
							Path.display(),
							Index
						)
					})?
					.to_string(),
			);
		}

		if Sources.is_empty() {
			return Err(format!(
				"RouteState refused: {}: corroboration row {} has empty \
				 `Sources`",
				Path.display(),
				Index
			));
		}

		let Independent = Row
			.get("Independent")
			.and_then(|Item| Item.as_bool())
			.ok_or_else(|| {
				format!(
					"RouteState refused: {}: corroboration row {} missing \
					 boolean `Independent`",
					Path.display(),
					Index
				)
			})?;

		let Agree = Row
			.get("Agree")
			.and_then(|Item| Item.as_bool())
			.ok_or_else(|| {
				format!(
					"RouteState refused: {}: corroboration row {} missing \
					 boolean `Agree`",
					Path.display(),
					Index
				)
			})?;

		let Witness = Row
			.get("Witness")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!(
					"RouteState refused: {}: corroboration row {} missing \
					 non-empty string `Witness`",
					Path.display(),
					Index
				)
			})?;

		if Out.contains_key(Surface) {
			return Err(format!(
				"RouteState refused: {}: duplicate corroboration `Surface`: \
				 {Surface}",
				Path.display()
			));
		}

		if Independent && !Agree {
			return Err(format!(
				"RouteState refused: {}: corroboration row {}: \
				 Independent_Requires_Agree",
				Path.display(),
				Index
			));
		}

		if Independent {
			if !Hosted::SourceFamily::Independent::Fn(&{
				let Eliminated:Vec<String> = Sources.iter().cloned().collect();

				Eliminated
			}) {
				return Err(format!(
					"RouteState refused: {}: corroboration row {}: \
					 Independent_Requires_Two_Families",
					Path.display(),
					Index
				));
			}
		}

		Out.insert(
			Surface.to_string(),
			Corroboration_Row {
				Sources:Sources.into_iter().collect(),

				Independent,

				Agree,

				Witness:Witness.to_string(),
			},
		);
	}

	Ok((Out, true))
}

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
use crate::RouteState::Input::Unobservable_Of::Fn as Unobservable_Of;
use crate::RouteState::Input::Routes_Of::Fn as Routes_Of;
use crate::RouteState::Existing::Existing_Promoted_Row::Struct as Existing_Promoted_Row;
use crate::RouteState::Existing::Existing_Ledger::Struct as Existing_Ledger;
use crate::RouteState::Existing::Existing_Of::Fn as Existing_Of;
use crate::RouteState::Check::Fn as Check;
