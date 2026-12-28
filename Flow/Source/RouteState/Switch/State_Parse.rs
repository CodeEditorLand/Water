//! # Flow::RouteState::Switch::State_Parse: State_Parse
//!
//! ## Contract
//!
//! - Leaf `Switch::State_Parse` of `Flow::RouteState`; the parent router
//!   contract applies.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::RouteState::{
	Check::Fn as Check,
	Existing::{
		Existing_Ledger::Struct as Existing_Ledger,
		Existing_Of::Fn as Existing_Of,
		Existing_Promoted_Row::Struct as Existing_Promoted_Row,
	},
	Input::{
		Corroboration_Of::Fn as Corroboration_Of,
		Corroboration_Row::Struct as Corroboration_Row,
		Policy_Of::Fn as Policy_Of,
		Policy_Row::Struct as Policy_Row,
		Routes_Of::Fn as Routes_Of,
		Strings_Of::Fn as Strings_Of,
		Target_Dir::Fn as Target_Dir,
		Unobservable_Of::Fn as Unobservable_Of,
	},
	State::Enum as State,
	Switch::{
		Demote::Fn as Demote,
		Emits_Product::Fn as Emits_Product,
		Promote::Fn as Promote,
		State_Name::Fn as State_Name,
	},
};
