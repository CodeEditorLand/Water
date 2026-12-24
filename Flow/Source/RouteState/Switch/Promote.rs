//! # Flow::RouteState::Switch::Promote: Promote
//!
//! ## Contract
//!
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
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates the switch; refuses `DriverCandidate -> ProductTile` and refuses
//!   `ProductTile` unless `Corroborated && Gate`; returns `To` on success.

pub fn Fn(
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

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::RouteState::State::Enum as State;
use crate::RouteState::Switch::State_Name::Fn as State_Name;
use crate::RouteState::Switch::State_Parse::Fn as State_Parse;
use crate::RouteState::Switch::Emits_Product::Fn as Emits_Product;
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
