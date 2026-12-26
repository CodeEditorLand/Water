//! # Flow::Flow::Support::Counts_Of: Counts_Of
//!
//! ## Contract
//!
//! - Leaf `Support::Counts_Of` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn(Path:&Path) -> Result<Value, String> {

	let Value = Hosted::JSON::Read::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(Value.get("counts").cloned().unwrap_or_else(|| json!({})))
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Flow::{
	Digest,
	Entry::{Live::Fn as Live, Live_Probe::Fn as Live_Probe},
	Pass::{
		Harness_Fn::Fn as Harness_Fn,
		Pass_Fn::Fn as Pass_Fn,
		Run::Fn as Run,
	},
	Revision,
	Support::{
		Common_Of::Fn as Common_Of,
		Editor_Sources::Fn as Editor_Sources,
		Events_Count::Fn as Events_Count,
		Field::Fn as Field,
		Live_Env::Fn as Live_Env,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
