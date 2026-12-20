//! # Flow::Promotion: explicit corroborated-row promotion to ProductTile
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: reads the existing
//!   `RouteState.json` ledger and `Corroboration.json` rows, requires
//!   `Coverage::Check` green for the resolved target directory, and calls
//!   `RouteState::Promote(From, ProductTile, true, true)` for every
//!   corroborated row (`Independent && Agree`) whose current state is
//!   `Observed` or `Corroborated`.
//! - `MUST` write each promoted row with `State: "ProductTile"`, `Product:
//!   true`, `Gate: true`, `Corroborated: true` and `From` set to the prior
//!   state name, then recompute `states`, `counts` (including corroboration
//!   counts) and append deterministic `promotions` entries and write
//!   `RouteState.json`.
//! - `MUST` validate the promoted ledger with `RouteState::Check` before
//!   returning success and report `promoted`, `productTile`, `total` and the
//!   route gate detail.
//! - Refuses missing `Corroboration.json` (`Corroboration_Missing`), a red
//!   route gate (`Route_Gate`), an invalid existing ledger, a corroboration row
//!   for an unknown or non-promotable surface (including
//!   `DriverCandidate_To_ProductTile`), non-independent or disagreeing
//!   evidence, and a ledger with no corroborated/product rows
//!   (`No_Corroborated_Rows`) as `Err(String)` (mechanism: `Result`).
//! - `RouteState::Fn` never promotes; only this explicit path writes
//!   `ProductTile`.
//!
//! ## Limits
//!
//! - Promotion is monotonic: it never demotes a row and is idempotent for rows
//!   already `ProductTile`.
//! - `Coverage::Check` gates the route partition (`gap`, `policyMissing`,
//!   `unmatched`); it does not re-run coverage generation.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use crate::RouteState::{self, State};

/// Resolves the directory holding `Coverage.json` / `RouteState.json` /
/// `Corroboration.json` through the shared Substrate marker resolver.
fn Target_Dir(WaterDir:&Path) -> PathBuf {

	Hosted::File::Resolve_Marked(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json", "Corroboration.json"],
	)
}

/// Returns the six switch states in ledger order.
fn States() -> [State; 6] {

	[
		State::DriverCandidate,

		State::Observed,

		State::Classified,

		State::Corroborated,

		State::ProductTile,

		State::Gap,
	]
}

/// Recomputes the `states` map and the state/corroboration counts from the
/// ledger rows.
fn Recompute(Ledger:&mut Value) -> Result<(usize, usize), String> {

	let Rows = Ledger
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| "Promotion refused: Surfaces_Missing".to_string())?
		.clone();

	let mut Lists:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for State in States() {
		Lists.insert(RouteState::State_Name(State).to_string(), Vec::new());
	}

	let mut Corroboration_Rows:usize = 0;

	let mut Corroboration_Disagreements:usize = 0;

	let mut Corroboration_Disagreement_Gaps:usize = 0;

	let mut Corroboration_Not_Independent:usize = 0;

	for Row in Rows.iter() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| "Promotion refused: Surface_Missing".to_string())?;

		let State_Text =
			Row.get("State").and_then(|Item| Item.as_str()).ok_or_else(
				|| format!("Promotion refused: State_Missing: {Surface}"),
			)?;

		let State = RouteState::State_Parse(State_Text).ok_or_else(|| {
			format!(
				"Promotion refused: Unknown_State: {Surface} = {State_Text}"
			)
		})?;

		Lists
			.entry(RouteState::State_Name(State).to_string())
			.or_default()
			.push(Surface.to_string());

		if let Some(Evidence) =
			Row.get("Corroboration").filter(|Item| Item.is_object())

		{
			Corroboration_Rows += 1;

			let Agree = Evidence
				.get("Agree")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			let Independent = Evidence
				.get("Independent")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			if !Agree {
				Corroboration_Disagreements += 1;
			}

			if Agree && !Independent {
				Corroboration_Not_Independent += 1;
			}
		}

		if Row
			.get("Classification")
			.and_then(|Item| Item.as_str())
			.is_some_and(|Item| Item == "Disagreement")

		{
			Corroboration_Disagreement_Gaps += 1;
		}
	}

	let Count =
		|Name:&str| -> usize { Lists.get(Name).map(Vec::len).unwrap_or(0) };

	let mut States_Value = serde_json::Map::new();

	for State in States() {
		let Name = RouteState::State_Name(State).to_string();

		States_Value.insert(
			Name.clone(),

			json!(Lists.get(&Name).cloned().unwrap_or_default()),
		);
	}

	Ledger["states"] = Value::Object(States_Value);

	let mut Counts = Ledger
		.get("counts")
		.cloned()
		.filter(|Item| Item.is_object())
		.unwrap_or_else(|| json!({}));

	if let Some(Object) = Counts.as_object_mut() {
		for State in States() {
			let Name = RouteState::State_Name(State).to_string();

			Object.insert(Name.clone(), json!(Count(&Name)));
		}

		Object.insert("total".into(), json!(Rows.len()));

		Object.insert(
			"corroborationCorroborated".into(),

			json!(Count("Corroborated")),
		);

		Object.insert(
			"corroborationDisagreements".into(),

			json!(Corroboration_Disagreements),
		);

		Object.insert(
			"corroborationDisagreementGaps".into(),

			json!(Corroboration_Disagreement_Gaps),
		);

		Object.insert(
			"corroborationNotIndependent".into(),

			json!(Corroboration_Not_Independent),
		);

		Object.insert("corroborationRows".into(), json!(Corroboration_Rows));
	}

	Ledger["counts"] = Counts;

	Ok((Count("ProductTile"), Rows.len()))
}

/// Promotes every corroborated `Observed`/`Corroborated` row to `ProductTile`
/// after the route gate passes, rewrites `RouteState.json`, validates it, and
/// returns the promotion summary.
///
/// # Errors
///
/// Returns `Promotion refused: ...` when `Coverage::Check` is red, the
/// corroboration ledger is missing or invalid, a corroborated row cannot be
/// promoted through `RouteState::Promote`, no corroborated row exists, or the
/// rewritten ledger fails `RouteState::Check`.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {

	let Target = Target_Dir(WaterDir);

	let Gate = Coverage::Coverage::Check(&Target)
		.map_err(|Error| format!("Promotion refused: Route_Gate: {Error}"))?;

	let (Corroboration, Present) =
		crate::Corroboration::Rows_Of(WaterDir, &Target)
			.map_err(|Error| format!("Promotion refused: {Error}"))?;

	if !Present {
		return Err("Promotion refused: Corroboration_Missing".into());
	}

	RouteState::Check(&Target).map_err(|Error| {
		format!("Promotion refused: Ledger_Invalid: {Error}")
	})?;

	let Path = Target.join("RouteState.json");

	let mut Ledger = Hosted::JSON::Read(&Path).map_err(|Error| {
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

			let State =
				RouteState::State_Parse(State_Text).ok_or_else(|| {
					format!(
						"Promotion refused: Unknown_State: {Surface} = {State_Text}"
					)
				})?;

			if State == State::ProductTile {
				let Corroborated = Row
					.get("Corroborated")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false);

				let Gate_Flag = Row
					.get("Gate")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false);

				let Product = Row
					.get("Product")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false);

				if !(Corroborated && Gate_Flag && Product) {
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

			RouteState::Promote(State, State::ProductTile, true, true)
				.map_err(|Error| format!("Promotion refused: {Error}"))?;

			let From = RouteState::State_Name(State);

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

	let (Product_Tile, Total) = Recompute(&mut Ledger)?;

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

	Hosted::JSON::Write(&Path, &Ledger)?;

	RouteState::Check(&Target).map_err(|Error| {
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
