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
	let Given = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

	Run(Editor, WaterDir, MaxPasses, true, &Given)
}

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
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
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;
