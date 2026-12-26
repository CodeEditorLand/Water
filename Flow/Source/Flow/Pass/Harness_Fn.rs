//! # Flow::Flow::Pass::Harness_Fn: Harness_Fn
//!
//! ## Contract
//!
//! - Leaf `Pass::Harness_Fn` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn(
	Editor:&Path,

	WaterDir:&Path,

	Port:u16,
) -> Result<Value, String> {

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

use crate::Flow::{
	Digest,
	Entry::{Live::Fn as Live, Live_Probe::Fn as Live_Probe},
	Pass::{Pass_Fn::Fn as Pass_Fn, Run::Fn as Run},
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
