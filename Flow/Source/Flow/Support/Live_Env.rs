//! # Flow::Flow::Support::Live_Env: Live_Env
//!
//! ## Contract
//!
//! - Leaf `Support::Live_Env` of `Flow::Flow`; the parent router contract applies.

pub(in crate::Flow) fn Fn() -> bool {
	std::env::var("WATER_FLOW_LIVE").map(|Item| Item == "1").unwrap_or(false)
}

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
use crate::Flow::Entry::Live::Fn as Live;
use crate::Flow::Entry::Live_Probe::Fn as Live_Probe;
use crate::Flow::Pass::Run::Fn as Run;
use crate::Flow::Pass::Pass_Fn::Fn as Pass_Fn;
use crate::Flow::Support::Probe_Path::Fn as Probe_Path;
use crate::Flow::Support::Live_Port::Fn as Live_Port;
use crate::Flow::Support::Events_Count::Fn as Events_Count;
use crate::Flow::Pass::Harness_Fn::Fn as Harness_Fn;
use crate::Flow::Support::Editor_Sources::Fn as Editor_Sources;
use crate::Flow::Support::Common_Of::Fn as Common_Of;
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;
