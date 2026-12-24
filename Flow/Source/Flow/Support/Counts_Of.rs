//! # Flow::Flow::Support::Counts_Of: Counts_Of
//!
//! ## Contract
//!
//! - Leaf `Support::Counts_Of` of `Flow::Flow`; the parent router contract applies.

pub(in crate::Flow) fn Fn(Path:&Path) -> Result<Value, String> {
	let Value = Hosted::JSON::Read::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(Value.get("counts").cloned().unwrap_or_else(|| json!({})))
}

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
use crate::Flow::Entry::Live::Fn as Live;
use crate::Flow::Entry::Live_Probe::Fn as Live_Probe;
use crate::Flow::Pass::Run::Fn as Run;
use crate::Flow::Pass::Pass_Fn::Fn as Pass_Fn;
use crate::Flow::Support::Live_Env::Fn as Live_Env;
use crate::Flow::Support::Probe_Path::Fn as Probe_Path;
use crate::Flow::Support::Live_Port::Fn as Live_Port;
use crate::Flow::Support::Events_Count::Fn as Events_Count;
use crate::Flow::Pass::Harness_Fn::Fn as Harness_Fn;
use crate::Flow::Support::Editor_Sources::Fn as Editor_Sources;
use crate::Flow::Support::Common_Of::Fn as Common_Of;
use crate::Flow::Support::Field::Fn as Field;
