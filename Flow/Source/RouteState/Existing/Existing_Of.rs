//! # Flow::RouteState::Existing::Existing_Of: Existing_Of
//!
//! ## Contract
//!
//! - Leaf `Existing::Existing_Of` of `Flow::RouteState`; the parent router
//!   contract applies.

pub(in crate::RouteState) fn Fn(
	Target:&Path,
) -> Result<Option<Existing_Ledger>, String> {

	let Path = Target.join("RouteState.json");

	if !Path.is_file() {
		return Ok(None);
	}

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState refused: Existing_Unreadable: {Error}")
	})?;

	if !Value.is_object() {
		return Err(format!(
			"RouteState refused: {}: expected a route-state object",

			Path.display()
		));
	}

	let mut Promoted:BBTreeMap<String, Existing_Promoted_Row> =
		BBTreeMap::new();

	if let Some(Rows_Value) = Value.get("surfaces") {
		let Some(Rows) = Rows_Value.as_array() else {
			return Err(format!(
				"RouteState refused: {}: `surfaces` must be an array",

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
						"RouteState refused: {}: existing row {} missing \
						 non-empty string `Surface`",
						Path.display(),

						Index
					)
				})?;

			if Row.get("State").and_then(|Item| Item.as_str()).ok_or_else(
				|| {
					format!(
						"RouteState refused: {}: existing row {} missing \
						 string `State`",
						Path.display(),

						Index
					)
				},
			)? != State_Name(State::ProductTile)

			{
				continue;
			}

			let From = Row
				.get("From")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())
				.unwrap_or("");

			if !(Row
				.get("Corroborated")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false)
				&& Row
					.get("Gate")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false)
				&& Row
					.get("Product")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false))

				|| !matches!(From, "Observed" | "Corroborated")

			{
				return Err(format!(
					"RouteState refused: Existing_ProductTile_Invalid: \
					 {Surface}"
				));
			}

			if Promoted.contains_key(Surface) {
				return Err(format!(
					"RouteState refused: Existing_Duplicate_Surface: \
					 {Surface}"
				));
			}

			Promoted.insert(
				Surface.to_string(),

				Existing_Promoted_Row { From:From.to_string() },
			);
		}
	}

	let Array_Of = |Key:&str| -> Result<Vec<Value>, String> {
		match Value.get(Key) {
			None | Some(Value::Null) => Ok(Vec::new()),

			Some(Item) => {
				Item.as_array().cloned().ok_or_else(|| {
					format!(
						"RouteState refused: {}: `{Key}` must be an array",

						Path.display()
					)
				})
			},
		}
	};

	Ok(Some(Existing_Ledger {
		Promoted,
		Promotions:Array_Of("promotions")?,
		Demotions:Array_Of("demotions")?,
	}))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::RouteState::{
	Check::Fn as Check,
	Existing::{
		Existing_Ledger::Struct as Existing_Ledger,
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
		Unobservable_Of::Fn as Unobservable_Of,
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
