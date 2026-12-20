//! # Flow::RouteState: R2P2 route-state ledger and switch gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory through `Hosted::File::Resolve_Marked` (`WaterDir` when it holds
//!   `Coverage.json` / `RouteState.json`, otherwise `WaterDir/Target`), reads
//!   `Coverage.json` `route` (`declared`, `observed`, `policySkipped`,
//!   `unobservable`, `control`, `gap`, `policyMissing`, `unmatched`),
//!   `Policy.json` `surfaces[]`, optional `Unobservable.json` (`{Surface,
//!   Witness}` rows), optional `Corroboration.json` (`{Surface, Sources,
//!   Independent, Agree, Witness}` rows) and any existing `RouteState.json`
//!   (`promotions`, `demotions` and promoted `ProductTile` rows), and writes
//!   deterministic `RouteState.json`.
//! - `MUST` assign each surface exactly one state: `Observed` for route
//!   observed without corroboration, `Corroborated` for route observed with
//!   corroboration (`Independent && Agree` with non-empty `Sources` spanning at
//!   least two distinct known source lineages), `Gap` with classification
//!   `Disagreement` for route observed whose corroboration disagrees
//!   (`Agree:false`), `Classified` for route
//!   policySkipped/unobservable/control, `Gap` for route gap, `DriverCandidate`
//!   for route-declared candidates with no observation/classification and for
//!   Policy/Corroboration rows outside the route partition; never emits
//!   `ProductTile` automatically (`ProductTile` only via explicit `Promote`
//!   with `Corroborated && Gate`).
//! - `MUST` preserve an existing promoted `ProductTile` row when its surface is
//!   still corroborated (`Independent && Agree` with non-empty `Sources`
//!   spanning at least two distinct known lineages, route observed and not in
//!   route `gap`) and the existing row carries `Corroborated:true`,
//!   `Gate:true`, `Product:true` and a non-`DriverCandidate` `From`; carry
//!   forward existing `promotions` and `demotions`; refuse
//!   `ProductTile_Corroboration_Lost` when a previously promoted surface no
//!   longer satisfies corroboration/gate/not-gap, and refuse malformed existing
//!   ledgers or invalid promoted rows without rewriting the ledger. Unpromoted
//!   rows are never promoted here.
//! - `MUST` validate every `Corroboration.json` row (non-empty `Surface`,
//!   non-empty `Sources` of non-empty strings, boolean `Independent`/`Agree`,
//!   non-empty `Witness`, unique `Surface`) and refuse malformed rows,
//!   `Independent:true` with `Agree:false`, and `Independent:true` with fewer
//!   than two distinct known source lineages (same-family `Harness/Events.json`
//!   + `Replay.json` and `Policy.json` + `Unobservable.json` are rejected).
//! - `MUST` sort surfaces, states, classifications, witnesses, sources and
//!   lists deterministically and write `{schema, basis, inputs, counts, states,
//!   classifications, corroboration, witnesses, policyMissing, unmatched,
//!   surfaces, promotions, demotions}`.
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates the switch; refuses `DriverCandidate -> ProductTile` and refuses
//!   `ProductTile` unless `Corroborated && Gate`; returns `To` on success.
//! - `Demote(From) -> Result<State, String>`: returns a row to `Gap` when its
//!   witness is stale; refuses `Gap`.
//! - `Check(WaterDir) -> Result<String, String>`: validates `RouteState.json`
//!   state/row/count consistency, classification witnesses, corroboration
//!   evidence (`Corroborated` rows carry independent agreeing sources spanning
//!   at least two distinct known lineages and a witness; `Independent:true`
//!   with `Agree:false` or fewer than two known lineages is refused;
//!   `Disagreement` rows are `Gap` with a witness) and the product boundary
//!   (only `ProductTile` rows carry `Product:true`, and only with corroboration
//!   and gate).
//! - `Emits_Product(State) -> bool`: true only for `ProductTile`.
//! - Refuses unreadable/malformed `Coverage.json`, malformed `Policy.json`,
//!   `Unobservable.json` or `Corroboration.json`, missing `route`, invalid
//!   unobservable/corroboration rows and unwritable `RouteState.json` as
//!   `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Corroboration is read only from an explicit `Corroboration.json` ledger;
//!   `Flow::Corroboration` derives that ledger from `Harness/Events.json`,
//!   `OracleExecution.json`, `Replay.json`, `Policy.json` and
//!   `Unobservable.json`, and `RouteState` does not derive rows itself. No row
//!   is promoted to `ProductTile` automatically; existing promoted rows are
//!   preserved only while corroboration/gate/not-gap still hold,
//!   `promotions`/`demotions` carry forward unchanged and `depth` is not
//!   recorded.
//! - `Policy.json`, `Unobservable.json`, `Corroboration.json` and a prior
//!   `RouteState.json` are optional inputs; their absence yields zero policy
//!   rows / zero witnesses / zero corroboration rows / zero promotions, never a
//!   silent `ProductTile`.
//! - Wired into the CLI `RouteState` verb only; not wired into `Selfcheck` yet.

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

/// A `Corroboration.json` row, reduced to the fields the switch needs.
struct Corroboration_Row {

	Sources:Vec<String>,

	Independent:bool,

	Agree:bool,

	Witness:String,
}

/// Resolves the directory holding `Coverage.json` / `RouteState.json`
/// through the shared Substrate marker resolver.
fn Target_Dir(WaterDir:&Path) -> PathBuf {

	Hosted::File::Resolve_Marked(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json"],
	)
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

/// Reads optional `Corroboration.json` rows `{Surface, Sources, Independent,
/// Agree, Witness}` from the resolved target directory or the Water root and
/// returns them keyed by surface; malformed rows, empty sources and duplicate
/// surfaces are refused.
fn Corroboration_Of(
	WaterDir:&Path,

	Target:&Path,
) -> Result<(BBTreeMap<String, Corroboration_Row>, bool), String> {

	let mut Out:BBTreeMap<String, Corroboration_Row> = BBTreeMap::new();

	let Target_Path = Target.join("Corroboration.json");

	let Water_Path = WaterDir.join("Corroboration.json");

	let Path = if Target_Path.is_file() {
		Target_Path
	} else if Water_Path.is_file() {
		Water_Path
	} else {
		return Ok((Out, false));
	};

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
		format!("RouteState refused: Corroboration_Unreadable: {Error}")
	})?;

	let Some(Rows) = Value.as_array() else {
		return Err(format!(
			"RouteState refused: {}: expected an array of corroboration rows",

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
					"RouteState refused: {}: corroboration row {} missing \
					 non-empty string `Surface`",
					Path.display(),

					Index
				)
			})?;

		let Some(Source_Rows) =
			Row.get("Sources").and_then(|Item| Item.as_array())

		else {
			return Err(format!(
				"RouteState refused: {}: corroboration row {} missing array \
				 `Sources`",
				Path.display(),

				Index
			));
		};

		let mut Sources:BBTreeSet<String> = BBTreeSet::new();

		for Source in Source_Rows {
			let Name = Source
				.as_str()
				.filter(|Item| !Item.trim().is_empty())
				.ok_or_else(|| {
				format!(
					"RouteState refused: {}: corroboration row {} \
						 `Sources` must contain non-empty strings",
					Path.display(),

					Index
				)
			})?;

			Sources.insert(Name.to_string());
		}

		if Sources.is_empty() {
			return Err(format!(
				"RouteState refused: {}: corroboration row {} has empty \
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
					"RouteState refused: {}: corroboration row {} missing \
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
					"RouteState refused: {}: corroboration row {} missing \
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
					"RouteState refused: {}: corroboration row {} missing \
					 non-empty string `Witness`",
					Path.display(),

					Index
				)
			})?;

		if Out.contains_key(Surface) {
			return Err(format!(
				"RouteState refused: {}: duplicate corroboration `Surface`: \
				 {Surface}",
				Path.display()
			));
		}

		if Independent && !Agree {
			return Err(format!(
				"RouteState refused: {}: corroboration row {}: \
				 Independent_Requires_Agree",
				Path.display(),

				Index
			));
		}

		if Independent {
			let Source_Names:Vec<String> = Sources.iter().cloned().collect();

			if !Hosted::SourceFamily::Independent(&Source_Names) {
				return Err(format!(
					"RouteState refused: {}: corroboration row {}: \
					 Independent_Requires_Two_Families",
					Path.display(),

					Index
				));
			}
		}

		Out.insert(
			Surface.to_string(),

			Corroboration_Row {
				Sources:Sources.into_iter().collect(),

				Independent,

				Agree,

				Witness:Witness.to_string(),
			},
		);
	}

	Ok((Out, true))
}

/// Reads route/variant rows from `<Target>/Policy.json` `routes` when present,
/// otherwise from the canonical `Policy::RouteRecord` table, and maps each row
/// to a deterministic route state (`ProductTile` for valid named routes,
/// `DriverCandidate` for valid combinations/profiles/overlays, `Classified`
/// for gated or invalid rows). Never promotes surfaces or mutates existing
/// promotions.
fn Routes_Of(Target:&Path) -> Result<Vec<Value>, String> {

	let Policy_Path = Target.join("Policy.json");

	let mut Raw:Vec<Value> = Vec::new();

	let mut From_Policy = false;

	if Policy_Path.is_file() {
		let Value = Hosted::JSON::Read(&Policy_Path).map_err(|Error| {
			format!("RouteState refused: Policy_Unreadable: {Error}")
		})?;

		if let Some(Routes_Value) = Value.get("routes") {
			let Some(Rows) = Routes_Value.as_array() else {
				return Err(format!(
					"RouteState refused: {}: `routes` must be an array",

					Policy_Path.display()
				));
			};

			for (Index, Row) in Rows.iter().enumerate() {
				for Key in ["ID", "Kind", "Status", "Reason"] {
					let Present = Row
						.get(Key)
						.and_then(Value::as_str)
						.map(|Text| !Text.trim().is_empty())
						.unwrap_or(false);

					if !Present {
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
		Raw = Policy::RouteRecord::Policy_Rows()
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

/// An existing promoted `ProductTile` row carried forward from a prior ledger.
struct Existing_Promoted_Row {

	From:String,
}

/// Existing `RouteState.json` fields that survive a rebuild: promoted rows and
/// the promotion/demotion history.
struct Existing_Ledger {

	Promoted:BBTreeMap<String, Existing_Promoted_Row>,

	Promotions:Vec<Value>,

	Demotions:Vec<Value>,
}

/// Reads optional existing `<Target>/RouteState.json`: collects promoted
/// `ProductTile` rows (requiring `Corroborated`, `Gate`, `Product` true and a
/// `From` of `Observed` or `Corroborated`) and carries forward `promotions`
/// and `demotions`. A missing ledger yields `None`; malformed JSON, malformed
/// arrays or an invalid promoted row is refused.
fn Existing_Of(Target:&Path) -> Result<Option<Existing_Ledger>, String> {

	let Path = Target.join("RouteState.json");

	if !Path.is_file() {
		return Ok(None);
	}

	let Value = Hosted::JSON::Read(&Path).map_err(|Error| {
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

			let State_Text = Row
				.get("State")
				.and_then(|Item| Item.as_str())
				.ok_or_else(|| {
					format!(
						"RouteState refused: {}: existing row {} missing \
						 string `State`",
						Path.display(),

						Index
					)
				})?;

			if State_Text != State_Name(State::ProductTile) {
				continue;
			}

			let Corroborated = Row
				.get("Corroborated")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			let Gate = Row
				.get("Gate")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			let Product = Row
				.get("Product")
				.and_then(|Item| Item.as_bool())
				.unwrap_or(false);

			let From = Row
				.get("From")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())
				.unwrap_or("");

			if !(Corroborated && Gate && Product)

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

	let Promotions = Array_Of("promotions")?;

	let Demotions = Array_Of("demotions")?;

	Ok(Some(Existing_Ledger { Promoted, Promotions, Demotions }))
}

/// Builds the deterministic `RouteState.json` ledger from `Coverage.json`
/// `route`, `Policy.json`, optional `Unobservable.json`, optional
/// `Corroboration.json` and any existing `RouteState.json`, writes it to the
/// target directory, validates it with `Check`, and returns the written JSON
/// value.
///
/// # Errors
///
/// Returns `RouteState refused: ...` when `Coverage.json` is missing or
/// malformed, `route` is missing, `Policy.json`, `Unobservable.json`,
/// `Corroboration.json` or an existing `RouteState.json` is malformed, an
/// existing promoted `ProductTile` row is invalid or lost corroboration, or
/// `RouteState.json` cannot be written or fails validation.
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

	let (Corroboration_Rows, Corroboration_Present) =
		Corroboration_Of(WaterDir, &Target)?;

	let Existing = Existing_Of(&Target)?;

	let Routes = Routes_Of(&Target)?;

	let Route_Product_Tile = Routes
		.iter()
		.filter(|Row| {
			Row.get("State").and_then(Value::as_str) == Some("ProductTile")
		})
		.count();

	let Route_Classified = Routes
		.iter()
		.filter(|Row| {
			Row.get("State").and_then(Value::as_str) == Some("Classified")
		})
		.count();

	let Route_Driver_Candidate = Routes
		.iter()
		.filter(|Row| {
			Row.get("State").and_then(Value::as_str) == Some("DriverCandidate")
		})
		.count();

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

	for Item in Corroboration_Rows.keys() {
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

	let mut Disagreement_Surfaces:Vec<String> = Vec::new();

	let mut Not_Independent_Surfaces:Vec<String> = Vec::new();

	let mut Preserved_Surfaces:BBTreeSet<String> = BBTreeSet::new();

	for Surface in All.iter() {
		let Corroboration = Corroboration_Rows.get(Surface);

		let (State, Classification) = if Route_Observed.contains(Surface) {
			match Corroboration {
				Some(Row) if !Row.Agree => (State::Gap, "Disagreement"),

				Some(Row)

					if Row.Independent
						&& Row.Agree
						&& Hosted::SourceFamily::Independent(&Row.Sources) =>
				{
					(State::Corroborated, "Observed")
				},

				_ => (State::Observed, "Observed"),
			}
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
		} else if Corroboration_Rows.contains_key(Surface) {
			(State::DriverCandidate, "CorroborationCandidate")
		} else {
			(State::DriverCandidate, "PolicyCandidate")
		};

		let Witness = match Classification {
			"PolicySkipped" => {
				Policy_Rows.get(Surface).and_then(|Row| Row.Reason.clone())
			},

			"Unobservable" => Unobservable_Witnesses.get(Surface).cloned(),

			"Control" => Some("control allowlist".to_string()),

			"Disagreement" => Corroboration.map(|Row| Row.Witness.clone()),

			"Observed" if State == State::Corroborated => {
				Corroboration.map(|Row| Row.Witness.clone())
			},

			_ => None,
		};

		if let Some(Text) = Witness.clone() {
			Witnesses.insert(Surface.clone(), Text);
		}

		if Classification == "Disagreement" {
			Disagreement_Surfaces.push(Surface.clone());
		}

		if let Some(Row) = Corroboration {
			if Row.Agree && !Row.Independent {
				Not_Independent_Surfaces.push(Surface.clone());
			}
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

		let Corroboration_Value = Corroboration
			.map(|Row| {
				json!({
					"Agree": Row.Agree,
					"Independent": Row.Independent,
					"Sources": &Row.Sources,
					"Witness": &Row.Witness,
				})
			})
			.unwrap_or(Value::Null);

		let From = match (State, Classification) {
			(State::DriverCandidate, _) => None,

			(State::Corroborated, _) => Some(State_Name(State::Observed)),

			(State::Gap, "Disagreement") => Some(State_Name(State::Observed)),

			_ => Some(State_Name(State::DriverCandidate)),
		};

		let Existing_Promoted =
			Existing.as_ref().and_then(|Ledger| Ledger.Promoted.get(Surface));

		let Preserved = if let Some(Row) = Existing_Promoted {
			let Still_Corroborated = State == State::Corroborated
				&& !Route_Gap.contains(Surface)

				&& Corroboration.is_some_and(|Item| {
					Item.Independent
						&& Item.Agree
						&& Hosted::SourceFamily::Independent(&Item.Sources)
				});

			if !Still_Corroborated {
				return Err(format!(
					"RouteState refused: ProductTile_Corroboration_Lost: \
					 {Surface}"
				));
			}

			Some(Row)
		} else {
			None
		};

		let (Row_State, Row_From, Row_Corroborated, Row_Gate, Row_Product) =
			match Preserved {
				Some(Row) => {
					(
						State::ProductTile,

						Some(Row.From.clone()),

						true,

						true,

						true,
					)
				},

				None => {
					(
						State,

						From.map(str::to_string),

						State == State::Corroborated,

						false,

						Emits_Product(State),
					)
				},
			};

		if Preserved.is_some() {
			Preserved_Surfaces.insert(Surface.clone());
		}

		Surfaces.push(json!({
			"Classification": Classification,
			"Corroborated": Row_Corroborated,
			"Corroboration": Corroboration_Value,
			"From": Row_From,
			"Gate": Row_Gate,
			"Policy": Policy_Value,
			"Product": Row_Product,
			"State": State_Name(Row_State),
			"Surface": Surface,
			"Witness": Witness,
		}));

		match Row_State {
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

	if let Some(Ledger) = &Existing {
		for Surface in Ledger.Promoted.keys() {
			if !Preserved_Surfaces.contains(Surface) {
				return Err(format!(
					"RouteState refused: ProductTile_Corroboration_Lost: \
					 {Surface}"
				));
			}
		}
	}

	let Promotions:Vec<Value> = Existing
		.as_ref()
		.map(|Ledger| Ledger.Promotions.clone())
		.unwrap_or_default();

	let Demotions:Vec<Value> = Existing
		.as_ref()
		.map(|Ledger| Ledger.Demotions.clone())
		.unwrap_or_default();

	let Counts = json!({
		"Classified": State_Classified.len(),
		"Corroborated": State_Corroborated.len(),
		"DriverCandidate": State_Driver_Candidate.len(),
		"Gap": State_Gap.len(),
		"Observed": State_Observed.len(),
		"ProductTile": State_Product_Tile.len(),
		"corroborationCorroborated": State_Corroborated.len(),
		"corroborationDisagreementGaps": Disagreement_Surfaces.len(),
		"corroborationDisagreements": Corroboration_Rows
			.values()
			.filter(|Row| !Row.Agree)
			.count(),
		"corroborationNotIndependent": Not_Independent_Surfaces.len(),
		"corroborationRows": Corroboration_Rows.len(),
		"policyRows": Policy_Rows.len(),
		"routeClassified": Route_Classified,
		"routeControl": Route_Control.len(),
		"routeDeclared": Route_Declared.len(),
		"routeDriverCandidate": Route_Driver_Candidate,
		"routeGap": Route_Gap.len(),
		"routeObserved": Route_Observed.len(),
		"routePolicyMissing": Route_Policy_Missing.len(),
		"routePolicySkipped": Route_Policy_Skipped.len(),
		"routeProductTile": Route_Product_Tile,
		"routeTotal": Routes.len(),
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
		"basis": "Coverage.json route partition + Policy.json + Unobservable.json + Corroboration.json + RouteState.json",
		"classifications": {
			"control": Route_Control.iter().collect::<Vec<&String>>(),
			"disagreement": &Disagreement_Surfaces,
			"gap": Route_Gap.iter().collect::<Vec<&String>>(),
			"policySkipped": Route_Policy_Skipped.iter().collect::<Vec<&String>>(),
			"unobservable": Route_Unobservable.iter().collect::<Vec<&String>>(),
		},
		"corroboration": {
			"disagreements": &Disagreement_Surfaces,
			"notIndependent": &Not_Independent_Surfaces,
			"rows": Corroboration_Rows.len(),
		},
		"counts": Counts,
		"demotions": Demotions,
		"inputs": {
			"Corroboration": {
				"path": "Corroboration.json",
				"present": Corroboration_Present,
				"rows": Corroboration_Rows.len(),
			},
			"Coverage": {
				"path": "Coverage.json",
				"present": true,
			},
			"Policy": {
				"path": "Policy.json",
				"present": Policy_Present,
				"routes": Routes.len(),
				"rows": Policy_Rows.len(),
			},
			"Unobservable": {
				"path": "Unobservable.json",
				"present": Unobservable_Present,
				"rows": Unobservable_Witnesses.len(),
			},
		},
		"policyMissing": Route_Policy_Missing.iter().collect::<Vec<&String>>(),
		"promotions": Promotions,
		"routeCounts": {
			"Classified": Route_Classified,
			"DriverCandidate": Route_Driver_Candidate,
			"ProductTile": Route_Product_Tile,
			"total": Routes.len(),
		},
		"routes": Routes,
		"schema": "RouteState/0.1.0",
		"states": States,
		"surfaces": Surfaces,
		"unmatched": Route_Unmatched.iter().collect::<Vec<&String>>(),
		"witnesses": Witnesses_Value,
	});

	Hosted::JSON::Write(&Target.join("RouteState.json"), &Value)?;

	Check(&Target).map_err(|Error| {
		format!("RouteState refused: Ledger_Invalid: {Error}")
	})?;

	Ok(Value)
}

/// Validates `RouteState.json`: row/state/count consistency, classification
/// witnesses, corroboration evidence (`Corroborated` rows carry independent
/// agreeing sources and a witness; `Disagreement` rows are `Gap` with a
/// witness; corroboration counts match the rows), sorted surfaces, and the
/// product boundary (`Product:true` only on `ProductTile`, and `ProductTile`
/// only with `Corroborated && Gate` and never directly from `DriverCandidate`).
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

	let mut Corroboration_Seen:usize = 0;

	let mut Corroboration_Corroborated:usize = 0;

	let mut Corroboration_Disagreement_Rows:usize = 0;

	let mut Corroboration_Disagreement_Gaps:usize = 0;

	let mut Corroboration_Not_Independent:usize = 0;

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

		let Corroboration =
			Row.get("Corroboration").filter(|Item| Item.is_object());

		let Corroboration_Independent = Corroboration
			.and_then(|Evidence| Evidence.get("Independent"))
			.and_then(|Item| Item.as_bool())
			.unwrap_or(false);

		let Corroboration_Agree = Corroboration
			.and_then(|Evidence| Evidence.get("Agree"))
			.and_then(|Item| Item.as_bool())
			.unwrap_or(false);

		let Corroboration_Sources:Vec<String> = Corroboration
			.and_then(|Evidence| Evidence.get("Sources"))
			.and_then(|Item| Item.as_array())
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Item| Item.as_str())
					.map(String::from)
					.collect()
			})
			.unwrap_or_default();

		let Corroboration_Family_Independent =
			Hosted::SourceFamily::Independent(&Corroboration_Sources);

		if let Some(Evidence) = Corroboration {
			let Sources_Ok = Evidence
				.get("Sources")
				.and_then(|Item| Item.as_array())
				.map(|Items| {
					!Items.is_empty()

						&& Items.iter().all(|Item| {
							Item.as_str()
								.map(|Text| !Text.trim().is_empty())
								.unwrap_or(false)
						})
				})
				.unwrap_or(false);

			let Witness_Ok = Evidence
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.map(|Text| !Text.trim().is_empty())
				.unwrap_or(false);

			let Independent_Ok = Evidence
				.get("Independent")
				.and_then(|Item| Item.as_bool())
				.is_some();

			let Agree_Ok =
				Evidence.get("Agree").and_then(|Item| Item.as_bool()).is_some();

			if !(Sources_Ok && Witness_Ok && Independent_Ok && Agree_Ok) {
				return Err(format!(
					"RouteState refused: Corroboration_Malformed: {Surface}"
				));
			}

			if Corroboration_Independent && !Corroboration_Agree {
				return Err(format!(
					"RouteState refused: Independent_Requires_Agree: {Surface}"
				));
			}

			if Corroboration_Independent && !Corroboration_Family_Independent {
				return Err(format!(
					"RouteState refused: \
					 Independent_Requires_Two_Families: {Surface}"
				));
			}

			Corroboration_Seen += 1;

			if !Corroboration_Agree {
				Corroboration_Disagreement_Rows += 1;
			}

			if Corroboration_Agree && !Corroboration_Independent {
				Corroboration_Not_Independent += 1;
			}
		}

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

		if State == State::Corroborated {
			let From =
				Row.get("From").and_then(|Item| Item.as_str()).unwrap_or("");

			if From == State_Name(State::DriverCandidate) {
				return Err(format!(
					"RouteState refused: \
					 Corroborated_From_DriverCandidate: {Surface}"
				));
			}

			if Corroboration.is_none()

				|| !Corroboration_Independent
				|| !Corroboration_Agree
			{
				return Err(format!(
					"RouteState refused: Corroborated_Requires_Evidence: \
					 {Surface}"
				));
			}

			if !Corroboration_Family_Independent {
				return Err(format!(
					"RouteState refused: \
					 Corroborated_Requires_Independent_Families: {Surface}"
				));
			}

			Corroboration_Corroborated += 1;
		}

		if State == State::Observed
			&& Corroboration.is_some()

			&& Corroboration_Independent
			&& Corroboration_Agree
			&& Corroboration_Family_Independent
		{
			return Err(format!(
				"RouteState refused: Observed_With_Corroboration: {Surface}"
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

		let Classification = Row
			.get("Classification")
			.and_then(|Item| Item.as_str())
			.unwrap_or("");

		if Classification == "Disagreement" {
			if State != State::Gap {
				return Err(format!(
					"RouteState refused: Disagreement_Requires_Gap: {Surface}"
				));
			}

			if Corroboration.is_none() || Corroboration_Agree {
				return Err(format!(
					"RouteState refused: \
					 Disagreement_Requires_Corroboration: {Surface}"
				));
			}

			let Witness = Row
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.trim();

			if Witness.is_empty() {
				return Err(format!(
					"RouteState refused: Disagreement_Missing_Witness: \
					 {Surface}"
				));
			}

			Corroboration_Disagreement_Gaps += 1;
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

	let Check_Count = |Key:&str, Expected_Count:usize| -> Result<(), String> {
		let Some(Item) = Counts_Value.get(Key) else {
			return Ok(());
		};

		let Listed = Item.as_u64().ok_or_else(|| {
			format!("RouteState refused: Count_Mismatch: {Key}")
		})? as usize;

		if Listed != Expected_Count {
			return Err(format!(
				"RouteState refused: Count_Mismatch: {Key} expected {} \
				 found {}",
				Expected_Count, Listed
			));
		}

		Ok(())
	};

	Check_Count("corroborationRows", Corroboration_Seen)?;

	Check_Count("corroborationCorroborated", Corroboration_Corroborated)?;

	Check_Count("corroborationDisagreements", Corroboration_Disagreement_Rows)?;

	Check_Count(
		"corroborationDisagreementGaps",

		Corroboration_Disagreement_Gaps,
	)?;

	Check_Count("corroborationNotIndependent", Corroboration_Not_Independent)?;

	if let Some(Routes_Value) = Value.get("routes") {
		let Some(Routes) = Routes_Value.as_array() else {
			return Err("RouteState refused: Routes_Invalid: routes".into());
		};

		let mut Route_Seen:BBTreeSet<String> = BBTreeSet::new();

		let mut Route_Last:Option<String> = None;

		let mut Route_Product = 0usize;

		let mut Route_Classified = 0usize;

		let mut Route_Driver = 0usize;

		for (Index, Row) in Routes.iter().enumerate() {
			let ID = Row
				.get("ID")
				.and_then(|Item| Item.as_str())
				.filter(|Item| !Item.trim().is_empty())
				.ok_or_else(|| {
					format!("RouteState refused: route {Index} missing ID")
				})?;

			if !Route_Seen.insert(ID.to_string()) {
				return Err(format!(
					"RouteState refused: Duplicate_Route_ID: {ID}"
				));
			}

			if let Some(Previous) = &Route_Last {
				if ID < Previous.as_str() {
					return Err(format!(
						"RouteState refused: Routes_Unsorted: {ID}"
					));
				}
			}

			Route_Last = Some(ID.to_string());

			let Status =
				Row.get("Status").and_then(|Item| Item.as_str()).unwrap_or("");

			if !matches!(Status, "Valid" | "Invalid" | "Gate") {
				return Err(format!(
					"RouteState refused: Route_Unknown_Status: {ID} = {Status}"
				));
			}

			let Route_State =
				Row.get("State").and_then(|Item| Item.as_str()).unwrap_or("");

			if !matches!(
				Route_State,

				"ProductTile" | "Classified" | "DriverCandidate"
			) {
				return Err(format!(
					"RouteState refused: Route_Unknown_State: {ID} = \
					 {Route_State}"
				));
			}

			if Route_State == "ProductTile" && Status != "Valid" {
				return Err(format!(
					"RouteState refused: Route_ProductTile_Invalid: {ID}"
				));
			}

			if Route_State == "Classified" {
				let Reason = Row
					.get("Reason")
					.and_then(|Item| Item.as_str())
					.unwrap_or("")
					.trim();

				if Reason.is_empty() {
					return Err(format!(
						"RouteState refused: Route_Classified_Missing_Reason: \
						 {ID}"
					));
				}

				Route_Classified += 1;
			} else if Route_State == "ProductTile" {
				Route_Product += 1;
			} else {
				Route_Driver += 1;
			}
		}

		Check_Count("routeTotal", Routes.len())?;

		Check_Count("routeProductTile", Route_Product)?;

		Check_Count("routeClassified", Route_Classified)?;

		Check_Count("routeDriverCandidate", Route_Driver)?;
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
