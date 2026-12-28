//! # Flow::Flow::Entry::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Entry::Fn` of `Flow::Flow`; the parent router contract applies.

pub fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,
) -> Result<Value, String> {

	let Given = if Live_Env() {
		Hosted::Environment::Typed::ReadWaterProbePath().unwrap_or_default()
	} else {
		String::new()
	};

	Run(Editor, WaterDir, MaxPasses, Live_Env(), &Given)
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
		Live_Env::Fn as Live_Env,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
