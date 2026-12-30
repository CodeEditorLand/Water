//! # Flow::RouteState::State: State
//!
//! ## Contract
//!
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates the switch; refuses `DriverCandidate -> ProductTile` and refuses
//!   `ProductTile` unless `Corroborated && Gate`; returns `To` on success.
//! - `Demote(From) -> Result<State, String>`: returns a row to `Gap` when its
//!   witness is stale; refuses `Gap`.
//! - `Emits_Product(State) -> bool`: true only for `ProductTile`.

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Enum {

	DriverCandidate,

	Observed,

	Classified,

	Corroborated,

	ProductTile,

	Gap,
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
	Switch::{
		Demote::Fn as Demote,
		Emits_Product::Fn as Emits_Product,
		Promote::Fn as Promote,
		State_Name::Fn as State_Name,
		State_Parse::Fn as State_Parse,
	},
};
