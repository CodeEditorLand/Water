//! # Flow::Flow::Support::Live_Env: Live_Env
//!
//! ## Contract
//!
//! - Leaf `Support::Live_Env` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn() -> bool {

	Hosted::Environment::Read::String("WATER_FLOW_LIVE")
		.map(|Item| Item == "1")
		.unwrap_or(false)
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
		Events_Count::Fn as Events_Count,
		Field::Fn as Field,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
