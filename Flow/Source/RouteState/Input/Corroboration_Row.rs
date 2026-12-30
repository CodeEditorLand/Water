//! # Flow::RouteState::Input::Corroboration_Row: Corroboration_Row
//!
//! ## Contract
//!
//! - Leaf `Input::Corroboration_Row` of `Flow::RouteState`; the parent router
//!   contract applies.

pub(in crate::RouteState) struct Struct {

	pub(in crate::RouteState) Sources:Vec<String>,

	pub(in crate::RouteState) Independent:bool,

	pub(in crate::RouteState) Agree:bool,

	pub(in crate::RouteState) Witness:String,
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
		State_Parse::Fn as State_Parse,
	},
};
