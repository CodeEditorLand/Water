//! # Flow::Flow::Support::Probe_Path: Probe_Path
//!
//! ## Contract
//!
//! - `MUST` validate the probe path and port before the first pass so a live
//!   refusal leaves no pass output (mechanism: `Probe_Path`/`Live_Port` before
//!   the loop).

pub fn Fn(WaterDir:&Path, Given:&str) -> Result<PathBuf, String> {

	let Given = Given.trim();

	let Probe = if Given.is_empty() {
		WaterDir.join("debug").join("probe.node")
	} else {
		PathBuf::from(Given)
	};

	if !Probe.is_file() {
		return Err(format!("Probe_Missing:{}", Probe.display()));
	}

	Ok(Probe)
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
	},
};
