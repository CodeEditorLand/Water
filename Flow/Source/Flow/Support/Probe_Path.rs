//! # Flow::Flow::Support::Probe_Path: Probe_Path
//!
//! ## Contract
//!
//! - `MUST` validate the probe path and port before the first pass so a live
//!   refusal leaves no pass output (mechanism: `Probe_Path`/`Live_Port` before
//!   the loop).

use std::path::{Path, PathBuf};
use serde_json::{Value, json};
use crate::Flow::Digest;
use crate::Flow::Revision;
use crate::Flow::Entry::Live::Fn as Live;
use crate::Flow::Entry::Live_Probe::Fn as Live_Probe;
use crate::Flow::Pass::Run::Fn as Run;
use crate::Flow::Pass::Pass_Fn::Fn as Pass_Fn;
use crate::Flow::Support::Live_Env::Fn as Live_Env;
use crate::Flow::Support::Live_Port::Fn as Live_Port;
use crate::Flow::Support::Events_Count::Fn as Events_Count;
use crate::Flow::Pass::Harness_Fn::Fn as Harness_Fn;
use crate::Flow::Support::Editor_Sources::Fn as Editor_Sources;
use crate::Flow::Support::Common_Of::Fn as Common_Of;
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;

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
