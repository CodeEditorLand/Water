//! # Flow::Flow::Entry::Fn: Fn
//!
//! ## Contract
//!
//! - Leaf `Entry::Fn` of `Flow::Flow`; the parent router contract applies.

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
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;

pub fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	MaxPasses:u32,
) -> Result<Value, String> {
	let Given = if Live_Env() {
		std::env::var("WATER_PROBE_PATH").unwrap_or_default()
	} else {
		String::new()
	};

	Run(Editor, WaterDir, MaxPasses, Live_Env(), &Given)
}
