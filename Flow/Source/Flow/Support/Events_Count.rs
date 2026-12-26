//! # Flow::Flow::Support::Events_Count: Events_Count
//!
//! ## Contract
//!
//! - Leaf `Support::Events_Count` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn(Value:&Value) -> u64 {

	Value
		.get("events")
		.and_then(Value::as_array)
		.map(|Items| Items.len() as u64)
		.unwrap_or(0)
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
		Counts_Of::Fn as Counts_Of,
		Editor_Sources::Fn as Editor_Sources,
		Field::Fn as Field,
		Live_Env::Fn as Live_Env,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
