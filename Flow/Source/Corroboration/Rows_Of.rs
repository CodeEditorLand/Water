//! # Flow::Corroboration::Rows_Of: Rows_Of
//!
//! ## Contract
//!
//! - `Rows_Of(WaterDir, Target) -> Result<(BBTreeMap<String, Row>, bool),
//!   String>`: reads and validates an existing `Corroboration.json` (target
//!   directory first, then Water root) for consumers such as `Flow::Promotion`;
//!   malformed rows, empty sources, duplicate surfaces, `Independent:true` with
//!   `Agree:false`, and `Independent:true` with fewer than two known lineages
//!   are refused.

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
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;

pub fn Fn(
	WaterDir:&Path,

	Target:&Path,
) -> Result<(BBTreeMap<String, Row>, bool), String> {
	let mut Out:BBTreeMap<String, Row> = BBTreeMap::new();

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
		format!("Corroboration refused: Corroboration_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"Corroboration refused: {}: expected an array of corroboration rows",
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
					"Corroboration refused: {}: corroboration row {} missing \
					 non-empty string `Surface`",
					Path.display(),
					Index
				)
			})?;

		let Some(Source_Rows) =
			Row.get("Sources").and_then(|Item| Item.as_array())
		else {
			return Err(format!(
				"Corroboration refused: {}: corroboration row {} missing array \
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
							"Corroboration refused: {}: corroboration row {} \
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
				"Corroboration refused: {}: corroboration row {} has empty \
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
					"Corroboration refused: {}: corroboration row {} missing \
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
					"Corroboration refused: {}: corroboration row {} missing \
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
					"Corroboration refused: {}: corroboration row {} missing \
					 non-empty string `Witness`",
					Path.display(),
					Index
				)
			})?;

		if Out.contains_key(Surface) {
			return Err(format!(
				"Corroboration refused: {}: duplicate corroboration `Surface`: \
				 {Surface}",
				Path.display()
			));
		}

		if Independent && !Agree {
			return Err(format!(
				"Corroboration refused: {}: corroboration row {}: \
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
					"Corroboration refused: {}: corroboration row {}: \
					 Independent_Requires_Two_Families",
					Path.display(),
					Index
				));
			}
		}

		Out.insert(
			Surface.to_string(),
			Row {
				Sources:Sources.into_iter().collect(),

				Independent,

				Agree,

				Witness:Witness.to_string(),
			},
		);
	}

	Ok((Out, true))
}
