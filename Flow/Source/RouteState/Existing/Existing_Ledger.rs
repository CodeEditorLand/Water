//! # Flow::RouteState::Existing::Existing_Ledger: Existing_Ledger
//!
//! ## Contract
//!
//! - Leaf `Existing::Existing_Ledger` of `Flow::RouteState`; the parent router
//!   contract applies.

pub(in crate::RouteState) struct Struct {

	pub(in crate::RouteState) Promoted:BBTreeMap<String, Existing_Promoted_Row>,

	pub(in crate::RouteState) Promotions:Vec<Value>,

	pub(in crate::RouteState) Demotions:Vec<Value>,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use crate::RouteState::{
	Check::Fn as Check,
	Existing::{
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
		State_Parse::Fn as State_Parse,
	},
};
