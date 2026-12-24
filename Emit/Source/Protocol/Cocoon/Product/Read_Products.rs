//! # Emit::Cocoon::Product::Read_Products: Reads `RouteState.json` and validates every `MainContext` surface row
//!
//! ## Contract
//!
//! - Leaf `Product::Read_Products` of `Emit::Cocoon`; the parent router contract applies.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;

use crate::Cocoon::Product::ProductRow::Struct as ProductRow;
use crate::Cocoon::Protocol::Read_Json::Fn as Read_Json;

/// Reads `RouteState.json` and validates every `MainContext` surface row.
pub(crate) fn Fn(
	WaterDir:&Path,

	Surfaces:&[String],
) -> Result<Vec<ProductRow>, String> {
	let Value = Read_Json(WaterDir, "RouteState.json", "RouteState")?;

	let Rows = Value
		.get("surfaces")
		.and_then(Value::as_array)
		.ok_or_else(|| "RouteState_Invalid:surfaces".to_string())?;

	let mut By_Surface:Vec<(String, ProductRow)> = Vec::new();

	for Row in Rows {
		let Some(Surface) = Row.get("Surface").and_then(Value::as_str) else {
			return Err("RouteState_Invalid:surface".into());
		};

		if !Surfaces.iter().any(|Item| Item == Surface) {
			continue;
		}

		let State = Row
			.get("State")
			.and_then(Value::as_str)
			.unwrap_or_default()
			.to_string();

		let Corroborated =
			Row.get("Corroborated").and_then(Value::as_bool).unwrap_or(false);

		let Product =
			Row.get("Product").and_then(Value::as_bool).unwrap_or(false);

		if State != "ProductTile" || !Corroborated || !Product {
			return Err(format!("RouteState_Invalid:non_product:{}", Surface));
		}

		if By_Surface.iter().any(|(Item, _)| Item == Surface) {
			return Err(format!("RouteState_Invalid:duplicate:{}", Surface));
		}

		let Corroboration =
			Row.get("Corroboration").and_then(Value::as_object).ok_or_else(
				|| format!("RouteState_Invalid:corroboration:{}", Surface),
			)?;

		let Independent = Corroboration
			.get("Independent")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Agree = Corroboration
			.get("Agree")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let Witness = Corroboration
			.get("Witness")
			.and_then(Value::as_str)
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| format!("RouteState_Invalid:witness:{}", Surface))?;

		if !Independent || !Agree {
			return Err(format!("RouteState_Invalid:non_product:{}", Surface));
		}

		let _ = Witness;

		By_Surface.push((
			Surface.to_string(),
			ProductRow { Corroborated, Product, State },
		));
	}

	let mut Out:Vec<ProductRow> = Vec::new();

	for Surface in Surfaces {
		let Some(Position) =
			By_Surface.iter().position(|(Item, _)| Item == Surface)
		else {
			return Err(format!("RouteState_Invalid:missing:{}", Surface));
		};

		Out.push(By_Surface.remove(Position).1);
	}

	Ok(Out)
}
