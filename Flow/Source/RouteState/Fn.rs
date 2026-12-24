//! # Flow::RouteState::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Fn` of `Flow::RouteState`; the parent router contract applies.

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
use crate::RouteState::Input::Routes_Of::Fn as Routes_Of;
use crate::RouteState::Existing::Existing_Promoted_Row::Struct as Existing_Promoted_Row;
use crate::RouteState::Existing::Existing_Ledger::Struct as Existing_Ledger;
use crate::RouteState::Existing::Existing_Of::Fn as Existing_Of;
use crate::RouteState::Check::Fn as Check;

pub fn Fn(WaterDir:&Path) -> Result<Value, String> {
	let Target = Target_Dir(WaterDir);

	let Coverage_Path = Target.join("Coverage.json");

	let Coverage = Hosted::JSON::Read::Fn(&Coverage_Path).map_err(|Error| {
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
						&& Hosted::SourceFamily::Independent::Fn(
							&Row.Sources,
						) =>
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

		let Preserved = if let Some(Row) =
			Existing.as_ref().and_then(|Ledger| Ledger.Promoted.get(Surface))
		{
			if !(State == State::Corroborated
				&& !Route_Gap.contains(Surface)
				&& Corroboration.is_some_and(|Item| {
					Item.Independent
						&& Item.Agree
						&& Hosted::SourceFamily::Independent::Fn(&Item.Sources)
				})) {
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
		"schema": "RouteState/0.0.1",
		"states": json!({
		"Classified": State_Classified,
		"Corroborated": State_Corroborated,
		"DriverCandidate": State_Driver_Candidate,
		"Gap": State_Gap,
		"Observed": State_Observed,
		"ProductTile": State_Product_Tile,
	}),
		"surfaces": Surfaces,
		"unmatched": Route_Unmatched.iter().collect::<Vec<&String>>(),
		"witnesses": Value::Object(
		Witnesses
			.iter()
			.map(|(Surface, Witness)| {
				(Surface.clone(), Value::String(Witness.clone()))
			})
			.collect(),
	),
	});

	Hosted::JSON::Write::Fn(&Target.join("RouteState.json"), &Value)?;

	Check(&Target).map_err(|Error| {
		format!("RouteState refused: Ledger_Invalid: {Error}")
	})?;

	Ok(Value)
}
