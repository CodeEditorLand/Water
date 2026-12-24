//! # Flow::RouteState::Check: Check
//!
//! ## Contract
//!
//! - `Check(WaterDir) -> Result<String, String>`: validates `RouteState.json`
//!   state/row/count consistency, classification witnesses, corroboration
//!   evidence (`Corroborated` rows carry independent agreeing sources spanning
//!   at least two distinct known lineages and a witness; `Independent:true`
//!   with `Agree:false` or fewer than two known lineages is refused;
//!   `Disagreement` rows are `Gap` with a witness) and the product boundary
//!   (only `ProductTile` rows carry `Product:true`, and only with corroboration
//!   and gate).

pub fn Fn(WaterDir:&Path) -> Result<String, String> {
	let Target = Target_Dir(WaterDir);

	let Path = Target.join("RouteState.json");

	let Value = Hosted::JSON::Read::Fn(&Path).map_err(|Error| {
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
			Hosted::SourceFamily::Independent::Fn(&Corroboration_Sources);

		if let Some(Evidence) = Corroboration {
			let Witness_Ok = Evidence
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.map(|Text| !Text.trim().is_empty())
				.unwrap_or(false);

			if !(Evidence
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
				.unwrap_or(false)
				&& Witness_Ok
				&& Evidence
					.get("Independent")
					.and_then(|Item| Item.as_bool())
					.is_some()
				&& Evidence
					.get("Agree")
					.and_then(|Item| Item.as_bool())
					.is_some())
			{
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
			if Row.get("From").and_then(|Item| Item.as_str()).unwrap_or("")
				== State_Name(State::DriverCandidate)
			{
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
			if Row.get("From").and_then(|Item| Item.as_str()).unwrap_or("")
				== State_Name(State::DriverCandidate)
			{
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

			if Row
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.trim()
				.is_empty()
			{
				return Err(format!(
					"RouteState refused: Classified_Missing_Witness: {Surface}"
				));
			}
		}

		if Row
			.get("Classification")
			.and_then(|Item| Item.as_str())
			.unwrap_or("")
			== "Disagreement"
		{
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

			if Row
				.get("Witness")
				.and_then(|Item| Item.as_str())
				.unwrap_or("")
				.trim()
				.is_empty()
			{
				return Err(format!(
					"RouteState refused: Disagreement_Missing_Witness: \
					 {Surface}"
				));
			}

			Corroboration_Disagreement_Gaps += 1;
		}

		Expected
			.entry(State_Name(State))
			.or_default()
			.push(Surface.to_string());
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

		let Expected_Names:Vec<&str> = Expected
			.get(Key)
			.map(|Items| Items.iter().map(String::as_str).collect())
			.unwrap_or_default();

		if {
			let Eliminated:Vec<&str> =
				Listed.iter().filter_map(|Item| Item.as_str()).collect();

			Eliminated
		} != Expected_Names
		{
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
				if Row
					.get("Reason")
					.and_then(|Item| Item.as_str())
					.unwrap_or("")
					.trim()
					.is_empty()
				{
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
