//! # Flow::RouteState::Switch::State_Parse: State_Parse
//!
//! ## Contract
//!
//! - Leaf `Switch::State_Parse` of `Flow::RouteState`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::RouteState::State::Enum as State;
use crate::RouteState::Switch::State_Name::Fn as State_Name;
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

pub fn Fn(Name:&str) -> Option<State> {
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
