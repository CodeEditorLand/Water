//! # Flow::RouteState::Input::Strings_Of: Strings_Of
//!
//! ## Contract
//!
//! - Leaf `Input::Strings_Of` of `Flow::RouteState`; the parent router contract applies.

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
use crate::RouteState::Input::Policy_Of::Fn as Policy_Of;
use crate::RouteState::Input::Unobservable_Of::Fn as Unobservable_Of;
use crate::RouteState::Input::Corroboration_Of::Fn as Corroboration_Of;
use crate::RouteState::Input::Routes_Of::Fn as Routes_Of;
use crate::RouteState::Existing::Existing_Promoted_Row::Struct as Existing_Promoted_Row;
use crate::RouteState::Existing::Existing_Ledger::Struct as Existing_Ledger;
use crate::RouteState::Existing::Existing_Of::Fn as Existing_Of;
use crate::RouteState::Check::Fn as Check;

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
