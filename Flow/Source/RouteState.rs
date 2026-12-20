//! # Flow::RouteState: R2P2 route-state ledger and switch gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory (`WaterDir` when it holds `Coverage.json`, otherwise
//!   `WaterDir/Target`), reads `Coverage.json` `route` (`declared`, `observed`,
//!   `policySkipped`, `unobservable`, `control`, `gap`, `policyMissing`,
//!   `unmatched`), `Policy.json` `surfaces[]` and optional `Unobservable.json`
//!   (`{Surface, Witness}` rows), and writes deterministic `RouteState.json`.
//! - `MUST` assign each surface exactly one state: `Observed` for route
//!   observed, `Classified` for route policySkipped/unobservable/control, `Gap`
//!   for route gap, `DriverCandidate` for route-declared candidates with no
//!   observation/classification and for Policy rows outside the route
//!   partition, and never `Corroborated`/`ProductTile` without corroboration
//!   and gate evidence.
//! - `MUST` sort surfaces, states, classifications, witnesses and lists
//!   deterministically and write `{schema, basis, inputs, counts, states,
//!   classifications, witnesses, policyMissing, unmatched, surfaces,
//!   promotions, demotions}`.
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates the switch; refuses `DriverCandidate -> ProductTile` and refuses
//!   `ProductTile` unless `Corroborated && Gate`; returns `To` on success.
//! - `Demote(From) -> Result<State, String>`: returns a row to `Gap` when its
//!   witness is stale; refuses `Gap`.
//! - `Check(WaterDir) -> Result<String, String>`: validates `RouteState.json`
//!   state/row/count consistency, classification witnesses and the product
//!   boundary (only `ProductTile` rows carry `Product:true`, and only with
//!   corroboration and gate).
//! - `Emits_Product(State) -> bool`: true only for `ProductTile`.
//! - Refuses unreadable/malformed `Coverage.json`, malformed `Policy.json` or
//!   `Unobservable.json`, missing `route`, invalid unobservable rows and
//!   unwritable `RouteState.json` as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - First slice: no corroboration source is read yet, so no row is
//!   `Corroborated` or `ProductTile`; `promotions`/`demotions` are empty and
//!   `depth` is not recorded.
//! - `Policy.json` and `Unobservable.json` are optional inputs; their absence
//!   yields zero policy rows / zero witnesses, never a silent `ProductTile`.
//! - Not wired into `Selfcheck` or the CLI yet.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};

/// Explicit R2P2 switch states. `Gap` is the demotion/refusal state.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum State {
	DriverCandidate,

	Observed,

	Classified,

	Corroborated,

	ProductTile,

	Gap,
}

/// Returns the ledger spelling of a state.
pub fn State_Name(State:State) -> &'static str {
	match State {
		State::DriverCandidate => "DriverCandidate",

		State::Observed => "Observed",

		State::Classified => "Classified",

		State::Corroborated => "Corroborated",

		State::ProductTile => "ProductTile",

		State::Gap => "Gap",
	}
}

/// Parses a ledger state name; unknown names are `None`.
pub fn State_Parse(Name:&str) -> Option<State> {
	match Name {
		"DriverCandidate" => Some(State::DriverCandidate),

		"Observed" => Some(State::Observed),

		"Classified" => Some(State::Classified),

		"Corroborated" => Some(State::Corroborated),

		"ProductTile" => Some(State::ProductTile),

		"Gap" => Some(State::Gap),

		_ => None,
	}
}

/// True only for the state allowed to emit product rows.
pub fn Emits_Product(State:State) -> bool {
	matches!(State, State::ProductTile)
}

/// Validates one R2P2 promotion. Refuses `DriverCandidate -> ProductTile`,
/// refuses `ProductTile` unless `Corroborated && Gate`, and refuses transitions
/// outside the switch chain.
pub fn Promote(
	From:State,

	To:State,

	Corroborated:bool,

	Gate:bool,
) -> Result<State, String> {
	if From == To {
		return Err(format!("RouteState refused: Already_{}", State_Name(To)));
	}

	if From == State::Gap {
		return Err("RouteState refused: Gap_Cannot_Promote".into());
	}

	if From == State::ProductTile {
		return Err("RouteState refused: ProductTile_Cannot_Promote".into());
	}

	if To == State::Gap {
		return Err("RouteState refused: Use_Demote_For_Gap".into());
	}

	if From == State::DriverCandidate && To == State::ProductTile {
		return Err("RouteState refused: DriverCandidate_To_ProductTile".into());
	}

	if To == State::ProductTile {
		if !Corroborated && !Gate {
			return Err(
				"RouteState refused: ProductTile_Requires_Corroboration_And_Gate"
					.into(),
			);
		}

		if !Corroborated {
			return Err(
				"RouteState refused: ProductTile_Requires_Corroboration".into(),
			);
		}

		if !Gate {
			return Err("RouteState refused: ProductTile_Requires_Gate".into());
		}

		if !matches!(From, State::Observed | State::Corroborated) {
			return Err(format!(
				"RouteState refused: ProductTile_From_{}",
				State_Name(From)
			));
		}

		return Ok(State::ProductTile);
	}

	if To == State::Corroborated {
		if !Corroborated {
			return Err(
				"RouteState refused: Corroborated_Requires_Corroboration"
					.into(),
			);
		}

		if !matches!(From, State::Observed | State::Classified) {
			return Err(format!(
				"RouteState refused: Corroborated_From_{}",
				State_Name(From)
			));
		}

		return Ok(State::Corroborated);
	}

	if To == State::Observed {
		if From != State::DriverCandidate {
			return Err(format!(
				"RouteState refused: Observed_From_{}",
				State_Name(From)
			));
		}

		return Ok(State::Observed);
	}

	if To == State::Classified {
		if !matches!(From, State::DriverCandidate | State::Observed) {
			return Err(format!(
				"RouteState refused: Classified_From_{}",
				State_Name(From)
			));
		}

		return Ok(State::Classified);
	}

	Err(format!(
		"RouteState refused: Illegal_Transition: {} -> {}",
		State_Name(From),
		State_Name(To)
	))
}

/// Demotes a row back to `Gap` when its witness is stale; `Gap` itself is
/// refused.
pub fn Demote(From:State) -> Result<State, String> {
	if From == State::Gap {
		return Err("RouteState refused: Already_Gap".into());
	}

	Ok(State::Gap)
}

/// A `Policy.json` surface row, reduced to the fields the switch needs.
struct Policy_Row {
	Strategy:Option<String>,

	Effect:Option<String>,

	Skip:bool,

	Reason:Option<String>,
}

/// Resolves the directory holding `Coverage.json` / `RouteState.json`.
fn Target_Dir(WaterDir:&Path) -> PathBuf {
	if WaterDir.join("Coverage.json").is_file()
		|| WaterDir.join("RouteState.json").is_file()
	{
		return WaterDir.to_path_buf();
	}

	let Target = WaterDir.join("Target");

	if Target.join("Coverage.json").is_file()
		|| Target.join("RouteState.json").is_file()
	{
		return Target;
	}

	WaterDir.to_path_buf()
}

/// Reads string arrays from a JSON object; missing or non-array values are
/// empty, and empty strings are ignored.
fn Strings_Of(Value:&Value, Key:&str) -> BBTreeSet<String> {
	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	let Some(Rows) = Value.get(Key).and_then(|Item| Item.as_array()) else {
		return Out;
	};

	for Row in Rows {
		if let Some(Name) = Row.as_str() {
			if !Name.is_empty() {
				Out.insert(Name.to_string());
			}
		}
	}

	Out
}

/// Reads `<Target>/Policy.json` `surfaces[]` rows; a missing file is an empty
/// map, malformed JSON or a malformed `surfaces` field is refused.
fn Policy_Of(
	Target:&Path,
) -> Result<(BBTreeMap<String, Policy_Row>, bool), String> {
	let mut Out:BBTreeMap<String, Policy_Row> = BBTreeMap::new();

	let Path = Target.join("Policy.json");

	if !Path.is_file() {
		return Ok((Out, false));
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("RouteState refused: Policy_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.get("surfaces").and_then(|Item| Item.as_array())
	else {
		return Ok((Out, true));
	};

	for Row in Rows {
		let Some(Surface) = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
		else {
			continue;
		};

		let Strategy = Row
			.get("Strategy")
			.and_then(|Item| Item.as_str())
			.map(String::from);

		let Effect =
			Row.get("Effect").and_then(|Item| Item.as_str()).map(String::from);

		let Skip =
			Row.get("Skip").and_then(|Item| Item.as_bool()).unwrap_or(false)
				|| Strategy.as_deref() == Some("Skip");

		let Reason =
			Row.get("Reason").and_then(|Item| Item.as_str()).map(String::from);

		Out.insert(
			Surface.to_string(),
			Policy_Row { Strategy, Effect, Skip, Reason },
		);
	}

	Ok((Out, true))
}

/// Reads optional `<Target>/Unobservable.json` rows `{Surface, Witness}` and
/// returns the witness per surface; malformed rows are refused.
fn Unobservable_Of(
	Target:&Path,
) -> Result<(BBTreeMap<String, String>, bool), String> {
	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	let Path = Target.join("Unobservable.json");

	if !Path.is_file() {
		return Ok((Out, false));
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("RouteState refused: Unobservable_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"RouteState refused: {}: expected an array of unobservable rows",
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
					"RouteState refused: {}: unobservable row {} missing \
					 non-empty string `Surface`",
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
					"RouteState refused: {}: unobservable row {} missing \
					 non-empty string `Witness`",
					Path.display(),
					Index
				)
			})?;

		Out.insert(Surface.to_string(), Witness.to_string());
	}

	Ok((Out, true))
}

/// Builds the deterministic `RouteState.json` ledger from `Coverage.json`
/// `route`, `Policy.json` and optional `Unobservable.json`, writes it to the
/// target directory, and returns the written JSON value.
///
/// # Errors
///
/// Returns `RouteState refused: ...` when `Coverage.json` is missing or
/// malformed, `route` is missing, `Policy.json` or `Unobservable.json` is
/// malformed, or `RouteState.json` cannot be written.
pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Target = Target_Dir(WaterDir);

	let Coverage_Path = Target.join("Coverage.json");

	let Coverage = Hosted::JSON::Read(&Coverage_Path).map_err(|Error| {
		format!(
			"RouteState refused: Coverage_Unreadable: {}: {Error}",
			Coverage_Path.display()
		)
	})?;

	let Route = Coverage
		.get("route")
		.filter(|Item| Item.is_object())
		.ok_or_else(|| {
			format!(
				"RouteState refused: Coverage_Route_Missing: {}",
				Coverage_Path.display()
			)
		})?;

	let Route_Declared = Strings_Of(Route, "declared");

	let Route_Observed = Strings_Of(Route, "observed");

	let Route_Policy_Skipped = Strings_Of(Route, "policySkipped");

	let Route_Unobservable = Strings_Of(Route, "unobservable");

	let Route_Control = Strings_Of(Route, "control");

	let Route_Gap = Strings_Of(Route, "gap");

	let Route_Policy_Missing = Strings_Of(Route, "policyMissing");

	let Route_Unmatched = if Coverage.get("unmatched").is_some() {
		Strings_Of(&Coverage, "unmatched")
	} else {
		Strings_Of(Route, "unmatched")
	};

	let (Policy_Rows, Policy_Present) = Policy_Of(&Target)?;

	let (Unobservable_Witnesses, Unobservable_Present) =
		Unobservable_Of(&Target)?;

	let mut All:BBTreeSet<String> = BBTreeSet::new();

	for Set in [
		&Route_Declared,
		&Route_Observed,
		&Route_Policy_Skipped,
		&Route_Unobservable,
		&Route_Control,
		&Route_Gap,
	] {
		for Item in Set.iter() {
			All.insert(Item.clone());
		}
	}

	for Item in Policy_Rows.keys() {
		All.insert(Item.clone());
	}

	for Item in Unobservable_Witnesses.keys() {
		All.insert(Item.clone());
	}

	let mut Surfaces:Vec<Value> = Vec::new();

	let mut State_Driver_Candidate:Vec<String> = Vec::new();

	let mut State_Observed:Vec<String> = Vec::new();

	let mut State_Classified:Vec<String> = Vec::new();

	let mut State_Corroborated:Vec<String> = Vec::new();

	let mut State_Product_Tile:Vec<String> = Vec::new();

	let mut State_Gap:Vec<String> = Vec::new();

	let mut Witnesses:BBTreeMap<String, String> = BBTreeMap::new();

	for Surface in All.iter() {
		let (State, Classification) = if Route_Observed.contains(Surface) {
			(State::Observed, "Observed")
		} else if Route_Policy_Skipped.contains(Surface) {
			(State::Classified, "PolicySkipped")
		} else if Route_Unobservable.contains(Surface) {
			(State::Classified, "Unobservable")
		} else if Route_Control.contains(Surface) {
			(State::Classified, "Control")
		} else if Route_Gap.contains(Surface) {
			(State::Gap, "Gap")
		} else if Route_Declared.contains(Surface) {
			(State::DriverCandidate, "RouteDeclared")
		} else if Unobservable_Witnesses.contains_key(Surface) {
			(State::Classified, "Unobservable")
		} else {
			(State::DriverCandidate, "PolicyCandidate")
		};

		let Witness = match Classification {
			"PolicySkipped" => {
				Policy_Rows.get(Surface).and_then(|Row| Row.Reason.clone())
			},

			"Unobservable" => Unobservable_Witnesses.get(Surface).cloned(),

			"Control" => Some("control allowlist".to_string()),

			_ => None,
		};

		if let Some(Text) = Witness.clone() {
			Witnesses.insert(Surface.clone(), Text);
		}

		let Policy_Value = Policy_Rows
			.get(Surface)
			.map(|Row| {
				json!({
					"Effect": Row.Effect.as_deref(),
					"Reason": Row.Reason.as_deref(),
					"Skip": Row.Skip,
					"Strategy": Row.Strategy.as_deref(),
				})
			})
			.unwrap_or(Value::Null);

		let From = match State {
			State::DriverCandidate => None,

			_ => Some(State_Name(State::DriverCandidate)),
		};

		Surfaces.push(json!({
			"Classification": Classification,
			"Corroborated": false,
			"From": From,
			"Gate": false,
			"Policy": Policy_Value,
			"Product": Emits_Product(State),
			"State": State_Name(State),
			"Surface": Surface,
			"Witness": Witness,
		}));

		match State {
			State::DriverCandidate => {
				State_Driver_Candidate.push(Surface.clone());
			},

			State::Observed => {
				State_Observed.push(Surface.clone());
			},

			State::Classified => {
				State_Classified.push(Surface.clone());
			},

			State::Corroborated => {
				State_Corroborated.push(Surface.clone());
			},

			State::ProductTile => {
				State_Product_Tile.push(Surface.clone());
			},

			State::Gap => {
				State_Gap.push(Surface.clone());
			},
		}
	}

	let Counts = json!({
		"Classified": State_Classified.len(),
		"Corroborated": State_Corroborated.len(),
		"DriverCandidate": State_Driver_Candidate.len(),
		"Gap": State_Gap.len(),
		"Observed": State_Observed.len(),
		"ProductTile": State_Product_Tile.len(),
		"policyRows": Policy_Rows.len(),
		"routeControl": Route_Control.len(),
		"routeDeclared": Route_Declared.len(),
		"routeGap": Route_Gap.len(),
		"routeObserved": Route_Observed.len(),
		"routePolicyMissing": Route_Policy_Missing.len(),
		"routePolicySkipped": Route_Policy_Skipped.len(),
		"routeUnmatched": Route_Unmatched.len(),
		"routeUnobservable": Route_Unobservable.len(),
		"total": Surfaces.len(),
		"unobservableRows": Unobservable_Witnesses.len(),
	});

	let States = json!({
		"Classified": State_Classified,
		"Corroborated": State_Corroborated,
		"DriverCandidate": State_Driver_Candidate,
		"Gap": State_Gap,
		"Observed": State_Observed,
		"ProductTile": State_Product_Tile,
	});

	let Witnesses_Value = Value::Object(
		Witnesses
			.iter()
			.map(|(Surface, Witness)| {
				(Surface.clone(), Value::String(Witness.clone()))
			})
			.collect(),
	);

	let Value = json!({
		"basis": "Coverage.json route partition + Policy.json + Unobservable.json",
		"classifications": {
			"control": Route_Control.iter().collect::<Vec<&String>>(),
			"gap": Route_Gap.iter().collect::<Vec<&String>>(),
			"policySkipped": Route_Policy_Skipped.iter().collect::<Vec<&String>>(),
			"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
		},
		"counts": Counts,
		"demotions": Vec::<Value>::new(),
		"inputs": {
			"Coverage": {
				"path": "Coverage.json",
				"present": true,
			},
			"Policy": {
				"path": "Policy.json",
				"present": Policy_Present,
				"rows": Policy_Rows.len(),
			},
			"Unobservable": {
				"path": "Unobservable.json",
				"present": Unobservable_Present,
				"rows": Unobservable_Witnesses.len(),
			},
		},
		"policyMissing": Route_Policy_Missing.iter().collect::<Vec<&String>>(),
		"promotions": Vec::<Value>::new(),
		"schema": "RouteState/0.1.0",
		"states": States,
		"surfaces": Surfaces,
		"unmatched": Route_Unmatched.iter().collect::<Vec<&String>>(),
		"witnesses": Witnesses_Value,
	});

	Hosted::JSON::Write(&Target.join("RouteState.json"), &Value)?;

	Ok(Value)
}

/// Validates `RouteState.json`: row/state/count consistency, classification
/// witnesses, sorted surfaces, and the product boundary (`Product:true` only
/// on `ProductTile`, and `ProductTile` only with `Corroborated && Gate` and
/// never directly from `DriverCandidate`).
///
/// # Errors
///
/// Returns `RouteState refused: ...` when the ledger is missing, malformed or
/// violates a switch invariant.
pub fn Check(WaterDir:&Path) -> Result<String, String> {
	let Target = Target_Dir(WaterDir);

	let Path = Target.join("RouteState.json");

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!(
			"RouteState refused: Ledger_Unreadable: {}: {Error}",
			Path.display()
		)
	})?;

	let Some(Surfaces) = Value.get("surfaces").and_then(|Item| Item.as_array())
	else {
		return Err("RouteState refused: Surfaces_Missing".into());
	};

	let Some(Counts_Value) =
		Value.get("counts").and_then(|Item| Item.as_object())
	else {
		return Err("RouteState refused: Counts_Missing".into());
	};

	let Some(States_Value) =
		Value.get("states").and_then(|Item| Item.as_object())
	else {
		return Err("RouteState refused: States_Missing".into());
	};

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Expected:BBTreeMap<&'static str, Vec<String>> = BBTreeMap::new();

	let mut Last:Option<String> = None;

	for (Index, Row) in Surfaces.iter().enumerate() {
		let Surface = Row
			.get("Surface")
			.and_then(|Item| Item.as_str())
			.filter(|Item| !Item.trim().is_empty())
			.ok_or_else(|| {
				format!("RouteState refused: row {Index} missing Surface")
			})?;

		if !Seen.insert(Surface.to_string()) {
			return Err(format!(
				"RouteState refused: Duplicate_Surface: {Surface}"
			));
		}

		if let Some(Previous) = &Last {
			if Surface < Previous.as_str() {
				return Err(format!(
					"RouteState refused: Surfaces_Unsorted: {Surface}"
				));
			}
		}

		Last = Some(Surface.to_string());

		let State_Name_Value =
			Row.get("State").and_then(|Item| Item.as_str()).ok_or_else(
				|| format!("RouteState refused: row {Surface} missing State"),
			)?;

		let State = State_Parse(State_Name_Value).ok_or_else(|| {
			format!(
				"RouteState refused: Unknown_State: {Surface} = \
				 {State_Name_Value}"
			)
		})?;

		let Corroborated = Row
			.get("Corroborated")
			.and_then(|Item| Item.as_bool())
			.unwrap_or(false);

		let Gate =
			Row.get("Gate").and_then(|Item| Item.as_bool()).unwrap_or(false);

		let Product =
			Row.get("Product").and_then(|Item| Item.as_bool()).unwrap_or(false);

		if Product != Emits_Product(State) {
			return Err(format!(
				"RouteState refused: Product_Flag_Mismatch: {Surface}"
			));
		}

		if Product && !(Corroborated && Gate) {
			return Err(format!(
				"RouteState refused: ProductTile_Requires_Corroboration_And_Gate: \
				 {Surface}"
			));
		}

		if State == State::ProductTile {
			let From =
				Row.get("From").and_then(|Item| Item.as_str()).unwrap_or("");

			if From == State_Name(State::DriverCandidate) {
				return Err(format!(
					"RouteState refused: DriverCandidate_To_ProductTile: \
					 {Surface}"
				));
			}

			if !(Corroborated && Gate) {
				return Err(format!(
					"RouteState refused: \
					 ProductTile_Requires_Corroboration_And_Gate: {Surface}"
				));
			}
		}

		if State == State::Corroborated && !Corroborated {
			return Err(format!(
				"RouteState refused: Corroborated_Requires_Corroboration: \
				 {Surface}"
			));
		}

		if State == State::DriverCandidate && (Corroborated || Gate) {
			return Err(format!(
				"RouteState refused: DriverCandidate_Has_Product_Evidence: \
				 {Surface}"
			));
		}

		if State == State::Classified {
			let Classification = Row
				.get("Classification")
				.and_then(|Item| Item.as_str())
				.unwrap_or("");

			if !matches!(
				Classification,
				"PolicySkipped" | "Unobservable" | "Control"
			) {
				return Err(format!(
					"RouteState refused: Classified_Unknown_Kind: {Surface} = \
					 {Classification}"
				));
			}

			let Witness = Row
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.trim();

			if Witness.is_empty() {
				return Err(format!(
					"RouteState refused: Classified_Missing_Witness: {Surface}"
				));
			}
		}

		let Key = State_Name(State);

		Expected.entry(Key).or_default().push(Surface.to_string());
	}

	for State in [
		State::DriverCandidate,
		State::Observed,
		State::Classified,
		State::Corroborated,
		State::ProductTile,
		State::Gap,
	] {
		let Key = State_Name(State);

		let Listed =
			States_Value.get(Key).and_then(|Item| Item.as_array()).ok_or_else(
				|| format!("RouteState refused: State_List_Missing: {Key}"),
			)?;

		let Listed_Names:Vec<&str> =
			Listed.iter().filter_map(|Item| Item.as_str()).collect();

		let Expected_Names:Vec<&str> = Expected
			.get(Key)
			.map(|Items| Items.iter().map(String::as_str).collect())
			.unwrap_or_default();

		if Listed_Names != Expected_Names {
			return Err(format!(
				"RouteState refused: State_List_Mismatch: {Key}"
			));
		}

		let Listed_Count = Counts_Value
			.get(Key)
			.and_then(|Item| Item.as_u64())
			.unwrap_or(u64::MAX) as usize;

		if Listed_Count != Expected_Names.len() {
			return Err(format!(
				"RouteState refused: Count_Mismatch: {Key} expected {} found \
				 {}",
				Expected_Names.len(),
				Listed_Count
			));
		}
	}

	let Total = Counts_Value
		.get("total")
		.and_then(|Item| Item.as_u64())
		.unwrap_or(u64::MAX) as usize;

	if Total != Surfaces.len() {
		return Err(format!(
			"RouteState refused: Count_Mismatch: total expected {} found {}",
			Surfaces.len(),
			Total
		));
	}

	Ok(format!(
		"routeState total {} DriverCandidate {} Observed {} Classified {} \
		 Corroborated {} ProductTile {} Gap {}",
		Surfaces.len(),
		Expected
			.get(State_Name(State::DriverCandidate))
			.map(Vec::len)
			.unwrap_or(0),
		Expected.get(State_Name(State::Observed)).map(Vec::len).unwrap_or(0),
		Expected.get(State_Name(State::Classified)).map(Vec::len).unwrap_or(0),
		Expected
			.get(State_Name(State::Corroborated))
			.map(Vec::len)
			.unwrap_or(0),
		Expected.get(State_Name(State::ProductTile)).map(Vec::len).unwrap_or(0),
		Expected.get(State_Name(State::Gap)).map(Vec::len).unwrap_or(0),
	))
}
