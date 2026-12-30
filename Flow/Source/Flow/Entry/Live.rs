//! # Flow::Flow::Entry::Live: Live
//!
//! ## Contract
//!
//! - `Fn(Editor:&Path, WaterDir:&Path, MaxPasses:u32) -> Result<Value,
//!   String>`: runs the fixpoint passes and writes `<WaterDir>/Flow.json`;
//!   `WATER_FLOW_LIVE=1` opts into the live harness. `Live(Editor, WaterDir,
//!   MaxPasses)` forces the live harness, `Live_Probe(Editor, WaterDir,
//!   MaxPasses, Given)` forces it with an explicit probe path.

pub fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,
) -> Result<Value, String> {

	let Given =
		Hosted::Environment::Typed::ReadWaterProbePath().unwrap_or_default();

	Run(Editor, WaterDir, MaxPasses, true, &Given)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Flow::{
	Digest,
	Entry::Live_Probe::Fn as Live_Probe,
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
