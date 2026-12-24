//! # Flow::RouteState::Input::Routes_Of: Routes_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Routes_Of` of `Flow::RouteState`; the parent router contract applies.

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
use crate::RouteState::Input::Corroboration_Of::Fn as Corroboration_Of;
use crate::RouteState::Existing::Existing_Promoted_Row::Struct as Existing_Promoted_Row;
use crate::RouteState::Existing::Existing_Ledger::Struct as Existing_Ledger;
use crate::RouteState::Existing::Existing_Of::Fn as Existing_Of;
use crate::RouteState::Check::Fn as Check;

pub(in crate::RouteState) fn Fn(Target:&Path) -> Result<Vec<Value>, String> {
	let Policy_Path = Target.join("Policy.json");

	let mut Raw:Vec<Value> = Vec::new();

	let mut From_Policy = false;

	if Policy_Path.is_file() {
		if let Some(Routes_Value) = Hosted::JSON::Read::Fn(&Policy_Path)
			.map_err(|Error| {
				format!("RouteState refused: Policy_Unreadable: {Error}")
			})?
			.get("routes")
		{
			let Some(Rows) = Routes_Value.as_array() else {
				return Err(format!(
					"RouteState refused: {}: `routes` must be an array",
					Policy_Path.display()
				));
			};

			for (Index, Row) in Rows.iter().enumerate() {
				for Key in ["ID", "Kind", "Status", "Reason"] {
					if !Row
						.get(Key)
						.and_then(Value::as_str)
						.map(|Text| !Text.trim().is_empty())
						.unwrap_or(false)
					{
						return Err(format!(
							"RouteState refused: {}: route row {Index} \
							 missing non-empty string `{Key}`",
							Policy_Path.display()
						));
					}
				}

				let Status =
					Row.get("Status").and_then(Value::as_str).unwrap_or("");

				if !matches!(Status, "Valid" | "Invalid" | "Gate") {
					return Err(format!(
						"RouteState refused: {}: route row {Index} unknown \
						 Status `{Status}`",
						Policy_Path.display()
					));
				}
			}

			From_Policy = true;

			Raw = Rows.clone();
		}
	}

	if !From_Policy {
		Raw = Policy::RouteRecord::Policy_Rows::Fn()
			.into_iter()
			.filter_map(|Row| serde_json::to_value(Row).ok())
			.collect();
	}

	let mut Out:Vec<Value> = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for (Index, Row) in Raw.iter().enumerate() {
		let Text = |Key:&str| -> String {
			Row.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
		};

		let ID = Text("ID");

		if ID.trim().is_empty() {
			return Err(format!(
				"RouteState refused: route row {Index} missing non-empty `ID`"
			));
		}

		if !Seen.insert(ID.clone()) {
			return Err(format!(
				"RouteState refused: duplicate route `ID`: {ID}"
			));
		}

		let Kind = Text("Kind");

		let Status = Text("Status");

		let Reason = Text("Reason");

		let Evidence = Text("Evidence");

		let Strategy = if Row
			.get("Strategy")
			.and_then(Value::as_str)
			.map(|Text| !Text.is_empty())
			.unwrap_or(false)
		{
			Text("Strategy")
		} else if Status == "Valid" {
			"Fuzz".to_string()
		} else {
			"Skip".to_string()
		};

		let (State, Classification) = if Status == "Valid" && Kind == "Route" {
			("ProductTile", "ValidRoute")
		} else if Status == "Valid" {
			("DriverCandidate", "ValidVariant")
		} else if Status == "Gate" {
			("Classified", "Gate")
		} else if Status == "Invalid" {
			("Classified", "Invalid")
		} else {
			return Err(format!(
				"RouteState refused: route `{ID}` unknown Status \
					 `{Status}`"
			));
		};

		let Witness = if Reason.trim().is_empty() {
			Evidence.clone()
		} else if Evidence.trim().is_empty() {
			Reason.clone()
		} else {
			format!("{}: {}", Reason, Evidence)
		};

		Out.push(json!({
			"Classification": Classification,
			"Compile": Text("Compile"),
			"Evidence": Evidence,
			"ExtensionHost": Text("ExtensionHost"),
			"ID": ID,
			"Kind": Kind,
			"Reason": Reason,
			"Route": Text("Route"),
			"Shell": Text("Shell"),
			"State": State,
			"Status": Status,
			"Strategy": Strategy,
			"Transport": Text("Transport"),
			"Witness": Witness,
			"Workbench": Text("Workbench"),
		}));
	}

	Out.sort_by(|Left, Right| {
		Left.get("ID")
			.and_then(Value::as_str)
			.cmp(&Right.get("ID").and_then(Value::as_str))
	});

	Ok(Out)
}
