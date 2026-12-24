//! # Emit::Route::Read: Reads and validates route rows from the R2P2 ledger
//!
//! ## Contract
//!
//! - Leaf `Read` of `Emit::Route`; the parent router contract applies.

/// Reads and validates route rows from the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing`, `RouteState_Invalid:<reason>` or
/// `Emit refused: No_Valid_Route_Rows` when the ledger/routes section is
/// missing, malformed or contains no product/valid route row.
pub fn Fn(WaterDir:&Path) -> Result<Selection, String> {
	let Path = Ledger_Path(WaterDir).ok_or_else(|| {
		format!(
			"RouteState_Missing: {}",
			WaterDir.join("RouteState.json").display()
		)
	})?;

	let Text_Value = Hosted::File::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState_Missing: {}: {Error}", Path.display())
	})?;

	let Value = Tabular::Record::JSON::Decode::Parse::Fn(&Text_Value)
		.map_err(|Error| format!("RouteState_Invalid:{}", Error))?;

	let Some(Routes_Value) = Value.get("routes") else {
		return Ok(Empty());
	};

	if Routes_Value.is_null() {
		return Ok(Empty());
	}

	let Some(Routes) = Routes_Value.as_array() else {
		return Err("RouteState_Invalid:routes".into());
	};

	let mut Rows:Vec<Row> = Vec::new();

	let mut Invariants:BBTreeSet<String> = BBTreeSet::new();

	let mut Invalid = 0usize;

	let mut Routes_Count = 0usize;

	let mut Combinations = 0usize;

	let mut Combinations_Valid = 0usize;

	let mut Combinations_Invalid = 0usize;

	let mut Profiles = 0usize;

	let mut Overlays = 0usize;

	let mut Valid = 0usize;

	let mut Gate = 0usize;

	for (Index, Item) in Routes.iter().enumerate() {
		let Prefix = format!("route:{Index}");

		let ID = Text(Item, "ID", &Prefix)?;

		let Kind = Text(Item, "Kind", &Prefix)?;

		let Status = Text(Item, "Status", &Prefix)?;

		let State = Text(Item, "State", &Prefix)?;

		let Reason = Text(Item, "Reason", &Prefix)?;

		let Evidence = Text(Item, "Evidence", &Prefix)?;

		if !matches!(Kind, "Route" | "Combination" | "Profile" | "Overlay") {
			return Err(format!(
				"RouteState_Invalid:route_kind:{}:{}",
				ID, Kind
			));
		}

		if !matches!(Status, "Valid" | "Invalid" | "Gate") {
			return Err(format!(
				"RouteState_Invalid:route_status:{}:{}",
				ID, Status
			));
		}

		if !matches!(State, "ProductTile" | "Classified" | "DriverCandidate") {
			return Err(format!(
				"RouteState_Invalid:route_state:{}:{}",
				ID, State
			));
		}

		if State == "ProductTile" && Status != "Valid" {
			return Err(format!(
				"RouteState_Invalid:route_product_invalid:{}",
				ID
			));
		}

		match Kind {
			"Route" => Routes_Count += 1,

			"Combination" => Combinations += 1,

			"Profile" => Profiles += 1,

			"Overlay" => Overlays += 1,

			_ => {},
		}

		match Status {
			"Valid" => Valid += 1,

			"Gate" => Gate += 1,

			_ => {},
		}

		if Status == "Invalid" {
			Invalid += 1;

			if Kind == "Combination" {
				Combinations_Invalid += 1;

				Invariants.insert(Reason.to_string());
			}
		}

		if Kind == "Combination" && Status == "Valid" {
			Combinations_Valid += 1;
		}

		if Status == "Valid"
			&& matches!(State, "ProductTile" | "DriverCandidate")
		{
			Rows.push(Row {
				ID:ID.to_string(),
				Kind:Kind.to_string(),
				Route:Item
					.get("Route")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Shell:Item
					.get("Shell")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Workbench:Item
					.get("Workbench")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				ExtensionHost:Item
					.get("ExtensionHost")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Transport:Item
					.get("Transport")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Compile:Item
					.get("Compile")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Status:Status.to_string(),
				State:State.to_string(),
				Reason:Reason.to_string(),
				Evidence:Evidence.to_string(),
			});
		}
	}

	if !Routes.is_empty() && Rows.is_empty() {
		return Err("Emit refused: No_Valid_Route_Rows".into());
	}

	Rows.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Ok(Selection {
		Rows,
		Invariants:Invariants.into_iter().collect(),
		Total:Routes.len(),
		Invalid,
		Routes:Routes_Count,
		Combinations,
		Combinations_Valid,
		Combinations_Invalid,
		Profiles,
		Overlays,
		Valid,
		Gate,
	})
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeSet;
use proc_macro2::TokenStream;
use quote::quote;
use serde_json::Value;

use crate::Route::Empty::Fn as Empty;
use crate::Route::Ledger_Path::Fn as Ledger_Path;
use crate::Route::Row::Struct as Row;
use crate::Route::Selection::Struct as Selection;
use crate::Route::Text::Fn as Text;
