//! # Flow::RouteState::Input::Strings_Of: Strings_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Strings_Of` of `Flow::RouteState`; the parent router contract
//!   applies.

pub(crate) fn Fn(Value:&Value, Key:&str) -> BBTreeSet<String> {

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
