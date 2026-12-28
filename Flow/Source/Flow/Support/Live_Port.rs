//! # Flow::Flow::Support::Live_Port: Live_Port
//!
//! ## Contract
//!
//! - `MUST` validate the probe path and port before the first pass so a live
//!   refusal leaves no pass output (mechanism: `Probe_Path`/`Live_Port` before
//!   the loop).

pub(in crate::Flow) fn Fn() -> Result<u16, String> {

	match Hosted::Environment::Read::String("WATER_FLOW_PORT") {
		Some(Text) if !Text.is_empty() => {
			Text.parse::<u16>()
				.map_err(|_| format!("Flow refused: Port_Invalid: {Text}"))
		},

		_ => Ok(9231),
	}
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
		Probe_Path::Fn as Probe_Path,
	},
};
