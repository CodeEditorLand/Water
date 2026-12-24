//! # Flow::Corroboration::Row: Row
//!
//! ## Contract
//!
//! - `Rows_Of(WaterDir, Target) -> Result<(BBTreeMap<String, Row>, bool),
//!   String>`: reads and validates an existing `Corroboration.json` (target
//!   directory first, then Water root) for consumers such as `Flow::Promotion`;
//!   malformed rows, empty sources, duplicate surfaces, `Independent:true` with
//!   `Agree:false`, and `Independent:true` with fewer than two known lineages
//!   are refused.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Target::Witness_Of::Fn as Witness_Of;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Target::Normalize_Oracle::Fn as Normalize_Oracle;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;

#[derive(Debug)]
pub struct Struct {
	/// Non-empty source names that agree on the surface.
	pub Sources:Vec<String>,

	/// Whether the sources are independent of each other.
	pub Independent:bool,

	/// Whether the sources agree on the surface.
	pub Agree:bool,

	/// Non-empty witness text explaining the agreement.
	pub Witness:String,
}
