//! # Flow::Flow::Pass::Harness_Fn: Harness_Fn
//!
//! ## Contract
//!
//! - Leaf `Pass::Harness_Fn` of `Flow::Flow`; the parent router contract applies.

pub(in crate::Flow) fn Fn(Editor:&Path, WaterDir:&Path, Port:u16) -> Result<Value, String> {
	let Editor = Editor.to_path_buf();

	let WaterDir = WaterDir.to_path_buf();

	std::thread::spawn(move || {
		let Runtime = tokio::runtime::Builder::new_multi_thread()
			.enable_all()
			.worker_threads(1)
			.build()
			.map_err(|Error| format!("Flow refused: Runtime: {Error}"))?;

		Runtime.block_on(Harness::Harness::Fn(&Editor, &WaterDir, Port))
	})
	.join()
	.map_err(|_| "Flow refused: Harness_Panicked".to_string())?
	.map_err(|Error| format!("Flow harness: {Error}"))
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
use crate::Flow::Support::Editor_Sources::Fn as Editor_Sources;
use crate::Flow::Support::Common_Of::Fn as Common_Of;
use crate::Flow::Support::Counts_Of::Fn as Counts_Of;
use crate::Flow::Support::Field::Fn as Field;
