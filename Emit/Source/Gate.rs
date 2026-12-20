//! # Emit::Gate: product-boundary gate for emitted rows
//!
//! ## Contract
//!
//! - `Require(<WaterDir>, <Surfaces>) -> Result<Report, String>`: reads the
//!   R2P2 ledger at `<WaterDir>/RouteState.json` (or
//!   `<WaterDir>/Target/RouteState.json`), validates its product boundary, and
//!   refuses any requested surface that is not `ProductTile` before any
//!   generated tree is written.
//! - `MUST` require `schema = "RouteState/0.1.0"`, `states.ProductTile` (sorted
//!   unique surface list) and `surfaces[]` rows with `Surface`, `State`,
//!   `From`, `Corroborated`, `Gate` and `Product`; a `ProductTile` row `MUST`
//!   have `Product: true`, `Corroborated: true`, `Gate: true` and `From` other
//!   than `DriverCandidate`; `states.ProductTile` `MUST` match the rows, and
//!   `counts.ProductTile` / `counts.total` `MUST` match when present.
//! - Refuses a missing ledger as `RouteState_Missing`, a malformed or
//!   inconsistent ledger as `RouteState_Invalid:<reason>`, and any non-product
//!   row as `Emit refused: Non_Product_Surface: total=<n> product=<n>
//!   refused=<n> sample=<first five sorted surfaces>` (mechanism: `Result`).
//! - `Report` exposes the requested `Total`, `Product` and `Refused` counts,
//!   the sorted `Sample` of refused surfaces, and the ledger `Ledger_Total` /
//!   `Ledger_ProductTile` counts.
//! - `Product_Tiles(<WaterDir>) -> Result<BBTreeSet<String>, String>`:
//!   validates the ledger with the same rules and returns the sorted
//!   `ProductTile` set so emitters can filter source-derived rows to product
//!   surfaces before asking `Require` to gate them.
//!
//! ## Limits
//!
//! - Reads the ledger independently instead of depending on `Flow::RouteState`
//!   because `Flow` already depends on `Emit`; the accepted shape mirrors
//!   `Flow::RouteState` (`schema: RouteState/0.1.0`).
//! - Does not promote or demote rows; promotion requires corroboration and the
//!   route gate in `Flow::RouteState`. `Require` still refuses any requested
//!   surface that is not `ProductTile`; emitters filter rows to `Product_Tiles`
//!   before requesting the gate.
//!
//! Because: the product plane must never emit a source-derived candidate row;
//! the explicit R2P2 switch is the only place research and product meet.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Ledger schema version this gate understands.
const SCHEMA:&str = "RouteState/0.1.0";

/// Accepted R2P2 states; only `ProductTile` may emit product rows.
const STATES:&[&str] = &[
	"DriverCandidate",

	"Observed",

	"Classified",

	"Corroborated",

	"ProductTile",

	"Gap",
];

/// Outcome of a passing product-boundary check.
pub struct Report {

	/// Number of unique requested surfaces.
	pub Total:usize,

	/// Number of requested surfaces that are `ProductTile`.
	pub Product:usize,

	/// Number of requested surfaces refused as non-product.
	pub Refused:usize,

	/// First five sorted refused surfaces, for the refusal report.
	pub Sample:Vec<String>,

	/// Number of surface rows in the ledger.
	pub Ledger_Total:usize,

	/// Number of `ProductTile` rows in the ledger.
	pub Ledger_ProductTile:usize,
}

/// Resolves the ledger path: `<WaterDir>/RouteState.json`, else
/// `<WaterDir>/Target/RouteState.json`.
fn Ledger_Path(WaterDir:&Path) -> Option<PathBuf> {

	let Direct = WaterDir.join("RouteState.json");

	if Direct.is_file() {
		return Some(Direct);
	}

	let Target = WaterDir.join("Target").join("RouteState.json");

	if Target.is_file() { Some(Target) } else { None }
}

/// Reads one required non-empty string field from a ledger row.
fn Row_Text<'A>(Row:&'A Value, Name:&str) -> Result<&'A str, String> {

	Row.get(Name)
		.and_then(Value::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.ok_or_else(|| format!("RouteState_Invalid:{}", Name))
}

/// Validates the ledger and returns its `ProductTile` surface set plus total
/// ledger row count.
fn Read_Ledger(WaterDir:&Path) -> Result<(BBTreeSet<String>, usize), String> {

	let Path = Ledger_Path(WaterDir).ok_or_else(|| {
		format!(
			"RouteState_Missing: {}",

			WaterDir.join("RouteState.json").display()
		)
	})?;

	let Text = Hosted::File::Read(&Path).map_err(|Error| {
		format!("RouteState_Missing: {}: {Error}", Path.display())
	})?;

	let Value = Tabular::JSON::Parse(&Text)
		.map_err(|Error| format!("RouteState_Invalid:{}", Error))?;

	let Schema = Value
		.get("schema")
		.and_then(Value::as_str)
		.ok_or_else(|| "RouteState_Invalid:schema".to_string())?;

	if Schema != SCHEMA {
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
		let Surface = Row_Text(Row, "Surface")?;

		if !Seen.insert(Surface.to_string()) {
			return Err(format!("RouteState_Invalid:duplicate:{}", Surface));
		}

		let State = Row_Text(Row, "State")?;

		if !STATES.contains(&State) {
			return Err(format!(
				"RouteState_Invalid:unknown_state:{}:{}",

				Surface, State
			));
		}

		let Corroborated =
			Row.get("Corroborated").and_then(Value::as_bool).unwrap_or(false);

		let Gate = Row.get("Gate").and_then(Value::as_bool).unwrap_or(false);

		let Product =
			Row.get("Product").and_then(Value::as_bool).unwrap_or(false);

		if Product != (State == "ProductTile") {
			return Err(format!(
				"RouteState_Invalid:product_flag_mismatch:{}",

				Surface
			));
		}

		if State == "ProductTile" {
			let From = Row.get("From").and_then(Value::as_str).unwrap_or("");

			if From == "DriverCandidate" {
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

/// Returns the sorted `ProductTile` surface set from the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing` or `RouteState_Invalid:<reason>` when the
/// ledger is absent or malformed.
pub fn Product_Tiles(WaterDir:&Path) -> Result<BBTreeSet<String>, String> {

	let (Tiles, _) = Read_Ledger(WaterDir)?;

	Ok(Tiles)
}

/// Refuses any requested surface that is not `ProductTile` in the R2P2 ledger.
///
/// # Errors
///
/// Returns `RouteState_Missing`, `RouteState_Invalid:<reason>` or
/// `Emit refused: Non_Product_Surface: ...` when the ledger is absent, invalid
/// or does not promote every requested surface to `ProductTile`.
pub fn Require(WaterDir:&Path, Surfaces:&[String]) -> Result<Report, String> {

	let (Product_Tiles, Ledger_Total) = Read_Ledger(WaterDir)?;

	let Requested:BBTreeSet<String> = Surfaces
		.iter()
		.filter(|Item| !Item.trim().is_empty())
		.cloned()
		.collect();

	let Refused:Vec<String> = Requested
		.iter()
		.filter(|Item| !Product_Tiles.contains(*Item))
		.cloned()
		.collect();

	let Product = Requested.len().saturating_sub(Refused.len());

	let Sample = Refused.iter().take(5).cloned().collect::<Vec<_>>();

	let Report = Report {
		Total:Requested.len(),

		Product,

		Refused:Refused.len(),

		Sample,

		Ledger_Total,

		Ledger_ProductTile:Product_Tiles.len(),
	};

	if Report.Refused > 0 {
		return Err(format!(
			"Emit refused: Non_Product_Surface: total={} product={} refused={} \
			 sample={}",
			Report.Total,

			Report.Product,

			Report.Refused,

			Report.Sample.join(",")
		));
	}

	Ok(Report)
}
