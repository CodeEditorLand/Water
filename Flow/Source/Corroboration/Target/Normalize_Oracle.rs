//! # Flow::Corroboration::Target::Normalize_Oracle: Normalize_Oracle
//!
//! ## Contract
//!
//! - Leaf `Target::Normalize_Oracle` of `Flow::Corroboration`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
use crate::Corroboration::Row::Struct as Row;
use crate::Corroboration::Target::Target_Dir::Fn as Target_Dir;
use crate::Corroboration::Target::Witness_Of::Fn as Witness_Of;
use crate::Corroboration::Read::Policy_Witnesses::Fn as Policy_Witnesses;
use crate::Corroboration::Read::Oracle_Surfaces::Fn as Oracle_Surfaces;
use crate::Corroboration::Read::Replay_Surfaces::Fn as Replay_Surfaces;
use crate::Corroboration::Read::Probe_Ports::Fn as Probe_Ports;
use crate::Corroboration::Read::Unobservable_Witnesses::Fn as Unobservable_Witnesses;
use crate::Corroboration::Rows_Of::Fn as Rows_Of;
use crate::RouteState::Input::Strings_Of::Fn as Strings_Of;

pub(in crate::Corroboration) fn Fn(Text:&str) -> String {
	Text.to_ascii_lowercase().replace("shape", "")
}
