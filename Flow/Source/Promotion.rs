//! # Flow::Promotion: explicit corroborated-row promotion to ProductTile
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: reads the existing
//!   `RouteState.json` ledger and `Corroboration.json` rows, requires
//!   `Coverage::Coverage::Gate::Check::Fn` green for the resolved target
//!   directory, and calls `RouteState::Switch::Promote::Fn(From, ProductTile,
//!   true, true)` for every corroborated row (`Independent && Agree`) whose
//!   current state is `Observed` or `Corroborated`.
//! - `MUST` write each promoted row with `State: "ProductTile"`, `Product:
//!   true`, `Gate: true`, `Corroborated: true` and `From` set to the prior
//!   state name, then recompute `states`, `counts` (including corroboration
//!   counts) and append deterministic `promotions` entries and write
//!   `RouteState.json`.
//! - `MUST` validate the promoted ledger with `RouteState::Check::Fn` before
//!   returning success and report `promoted`, `productTile`, `total` and the
//!   route gate detail.
//! - Refuses missing `Corroboration.json` (`Corroboration_Missing`), a red
//!   route gate (`Route_Gate`), an invalid existing ledger, a corroboration row
//!   for an unknown or non-promotable surface (including
//!   `DriverCandidate_To_ProductTile`), non-independent or disagreeing
//!   evidence, and a ledger with no corroborated/product rows
//!   (`No_Corroborated_Rows`) as `Err(String)` (mechanism: `Result`).
//! - `RouteState::Fn::Fn` never promotes; only this explicit path writes
//!   `ProductTile`.
//!
//! ## Limits
//!
//! - Promotion is monotonic: it never demotes a row and is idempotent for rows
//!   already `ProductTile`.
//! - `Coverage::Coverage::Gate::Check::Fn` gates the route partition (`gap`,
//!   `policyMissing`, `unmatched`); it does not re-run coverage generation.

mod Recompute;

mod States;

mod Target_Dir;

/// Promotes every corroborated `Observed`/`Corroborated` row to `ProductTile`
/// after the route gate passes, rewrites `RouteState.json`, validates it, and
/// returns the promotion summary.
///
/// # Errors
///
/// Returns `Promotion refused: ...` when `Coverage::Coverage::Gate::Check::Fn`
/// is red, the corroboration ledger is missing or invalid, a corroborated row
/// cannot be promoted through `RouteState::Switch::Promote::Fn`, no
/// corroborated row exists, or the rewritten ledger fails
/// `RouteState::Check::Fn`.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Target = Target_Dir::Fn(WaterDir);

	let Gate = Coverage::Coverage::Gate::Check::Fn(&Target)
		.map_err(|Error| format!("Promotion refused: Route_Gate: {Error}"))?;

	let (Corroboration, Present) =
		crate::Corroboration::Rows_Of::Fn(WaterDir, &Target)
			.map_err(|Error| format!("Promotion refused: {Error}"))?;

	if !Present {
		return Err("Promotion refused: Corroboration_Missing".into());
	}

	RouteState::Check::Fn(&Target).map_err(|Error| {
		format!("Promotion refused: Ledger_Invalid: {Error}")
	})?;

	let Path = Target.join("RouteState.json");

	let mut Ledger = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
		format!("Promotion refused: Ledger_Unreadable: {Error}")
	})?;

	let mut Index:BBTreeMap<String, usize> = BBTreeMap::new();

	{
		let Surfaces = Ledger
			.get("surfaces")
			.and_then(|Item| Item.as_array())
			.ok_or_else(|| "Promotion refused: Surfaces_Missing".to_string())?;

		for (At, Row) in Surfaces.iter().enumerate() {
			let Some(Surface) = Row
				.get("Surface")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())

			else {
				continue;
			};

			Index.insert(Surface.to_string(), At);
		}
	}

	let mut New_Promotions:Vec<Value> = Vec::new();

	let mut Promoted:usize = 0;

	{
		let Surfaces = Ledger
			.get_mut("surfaces")
			.and_then(|Item| Item.as_array_mut())
			.ok_or_else(|| "Promotion refused: Surfaces_Missing".to_string())?;

		for (Surface, Evidence) in Corroboration.iter() {
			let Some(At) = Index.get(Surface) else {
				return Err(format!(
					"Promotion refused: Unknown_Surface: {Surface}"
				));
			};

			let Row = &mut Surfaces[*At];

			let State_Text =
				Row.get("State").and_then(|Item| Item.as_str()).ok_or_else(
					|| format!("Promotion refused: State_Missing: {Surface}"),
				)?;

			let State = RouteState::Switch::State_Parse::Fn(State_Text)
				.ok_or_else(|| {
					format!(
						"Promotion refused: Unknown_State: {Surface} = {State_Text}"
					)
				})?;

			if State == State::ProductTile {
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

				{
					return Err(format!(
						"Promotion refused: ProductTile_Invalid: {Surface}"
					));
				}

				continue;
			}

			if !Evidence.Independent {
				return Err(format!(
					"Promotion refused: Corroboration_Not_Independent: \
					 {Surface}"
				));
			}

			if !Evidence.Agree {
				return Err(format!(
					"Promotion refused: Corroboration_Disagreement: {Surface}"
				));
			}

			RouteState::Switch::Promote::Fn(
				State,

				State::ProductTile,

				true,

				true,
			)
			.map_err(|Error| format!("Promotion refused: {Error}"))?;

			let From = RouteState::Switch::State_Name::Fn(State);

			if !Row.get("Corroboration").is_some_and(|Item| Item.is_object()) {
				Row["Corroboration"] = json!({
					"Agree": Evidence.Agree,
					"Independent": Evidence.Independent,
					"Sources": &Evidence.Sources,
					"Witness": &Evidence.Witness,
				});
			}

			Row["State"] = json!("ProductTile");

			Row["From"] = json!(From);

			Row["Corroborated"] = json!(true);

			Row["Gate"] = json!(true);

			Row["Product"] = json!(true);

			New_Promotions.push(json!({
				"Corroborated": true,
				"From": From,
				"Gate": true,
				"Surface": Surface,
				"To": "ProductTile",
			}));

			Promoted += 1;
		}
	}

	let (Product_Tile, Total) = Recompute::Fn(&mut Ledger)?;

	if Promoted == 0 && Product_Tile == 0 {
		return Err("Promotion refused: No_Corroborated_Rows".into());
	}

	let mut Promotions:Vec<Value> = Ledger
		.get("promotions")
		.and_then(|Item| Item.as_array())
		.cloned()
		.unwrap_or_default();

	Promotions.extend(New_Promotions);

	Promotions.sort_by(|Left, Right| {
		let Key = |Item:&Value| {
			(
				Item.get("Surface")
					.and_then(|Part| Part.as_str())
					.unwrap_or("")
					.to_string(),

				Item.get("From")
					.and_then(|Part| Part.as_str())
					.unwrap_or("")
					.to_string(),
			)
		};

		Key(Left).cmp(&Key(Right))
	});

	Promotions.dedup();

	Ledger["promotions"] = Value::Array(Promotions);

	Hosted::JSON::Write::Fn(&Path, &Ledger)?;

	RouteState::Check::Fn(&Target).map_err(|Error| {
		format!("Promotion refused: Ledger_Invalid: {Error}")
	})?;

	Ok(json!({
		"corroborationRows": Corroboration.len(),
		"gate": Gate,
		"productTile": Product_Tile,
		"promoted": Promoted,
		"total": Total,
	}))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use crate::{RouteState, RouteState::State::Enum as State};
