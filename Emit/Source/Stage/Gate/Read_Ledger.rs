//! # Emit::Gate::Read_Ledger: validate the R2P2 ledger
//!
//! ## Contract
//!
//! - `Fn(WaterDir) -> Result<(BBTreeSet<String>, usize), String>`: validates
//!   the ledger and returns its `ProductTile` surface set plus total ledger row
//!   count.
//! - Refuses a missing ledger as `RouteState_Missing` and a malformed or
//!   inconsistent ledger as `RouteState_Invalid:<reason>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the ledger independently instead of depending on `Flow::RouteState`.

/// Validates the ledger and returns its `ProductTile` surface set plus total
/// ledger row count.
pub(super) fn Fn(WaterDir:&Path) -> Result<(BBTreeSet<String>, usize), String> {

	let Path = crate::Route::Ledger_Path::Fn(WaterDir).ok_or_else(|| {
		format!(
			"RouteState_Missing: {}",

			WaterDir.join("RouteState.json").display()
		)
	})?;

	let Text = Hosted::File::Read::Fn(&Path).map_err(|Error| {
		format!("RouteState_Missing: {}: {Error}", Path.display())
	})?;

	let Value = Tabular::Record::JSON::Decode::Parse::Fn(&Text)
		.map_err(|Error| format!("RouteState_Invalid:{}", Error))?;

	let Schema = Value
		.get("schema")
		.and_then(Value::as_str)
		.ok_or_else(|| "RouteState_Invalid:schema".to_string())?;

	if Schema != Schema::Const {
		return Err(format!("RouteState_Invalid:schema:{}", Schema));
	}

	let States = Value
		.get("states")
		.and_then(Value::as_object)
		.ok_or_else(|| "RouteState_Invalid:states".to_string())?;

	let Product_List = States
		.get("ProductTile")
		.and_then(Value::as_array)
		.ok_or_else(|| "RouteState_Invalid:states.ProductTile".to_string())?;

	let mut Listed_Product:BBTreeSet<String> = BBTreeSet::new();

	for Item in Product_List {
		let Surface =
			Item.as_str().filter(|Item| !Item.trim().is_empty()).ok_or_else(
				|| "RouteState_Invalid:states.ProductTile.row".to_string(),
			)?;

		if !Listed_Product.insert(Surface.to_string()) {
			return Err(format!(
				"RouteState_Invalid:duplicate_product:{}",

				Surface
			));
		}
	}

	let Rows = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "RouteState_Invalid:surfaces".to_string())?;

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Row_Product:BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		let Surface = Row_Text::Fn(Row, "Surface")?;

		if !Seen.insert(Surface.to_string()) {
			return Err(format!("RouteState_Invalid:duplicate:{}", Surface));
		}

		let State = Row_Text::Fn(Row, "State")?;

		if !States::Const.contains(&State) {
			return Err(format!(
				"RouteState_Invalid:unknown_state:{}:{}",

				Surface, State
			));
		}

		let Corroborated =
			Row.get("Corroborated").and_then(Value::as_bool).unwrap_or(false);

		let Gate = Row.get("Gate").and_then(Value::as_bool).unwrap_or(false);

		if Row.get("Product").and_then(Value::as_bool).unwrap_or(false)

			!= (State == "ProductTile")

		{
			return Err(format!(
				"RouteState_Invalid:product_flag_mismatch:{}",

				Surface
			));
		}

		if State == "ProductTile" {
			if Row.get("From").and_then(Value::as_str).unwrap_or("")

				== "DriverCandidate"
			{
				return Err(format!(
					"RouteState_Invalid:driver_candidate_to_product_tile:{}",

					Surface
				));
			}

			if !(Corroborated && Gate) {
				return Err(format!(
					"RouteState_Invalid:product_tile_requires_corroboration_and_gate:{}",

					Surface
				));
			}

			Row_Product.insert(Surface.to_string());
		}
	}

	if Row_Product != Listed_Product {
		return Err("RouteState_Invalid:state_list_mismatch:ProductTile".into());
	}

	if let Some(Counts) = Value.get("counts").and_then(Value::as_object) {
		if let Some(Count) = Counts.get("ProductTile").and_then(Value::as_u64) {
			if Count as usize != Row_Product.len() {
				return Err(format!(
					"RouteState_Invalid:count_mismatch:ProductTile:{}",

					Count
				));
			}
		}

		if let Some(Count) = Counts.get("total").and_then(Value::as_u64) {
			if Count as usize != Rows.len() {
				return Err(format!(
					"RouteState_Invalid:count_mismatch:total:{}",

					Count
				));
			}
		}
	}

	Ok((Row_Product, Rows.len()))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use super::{Row_Text, Schema, States};
