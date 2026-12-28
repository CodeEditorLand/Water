//! # Harness::Test::Harness::Events::Events_Main_Target_Records_Switch_Row_Per_Target: Events_Main_Target_Records_Switch_Row_Per_Target
//!
//! ## Contract
//!
//! - Leaf `Events::Events_Main_Target_Records_Switch_Row_Per_Target` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves the main target has a non-zero count and every target carries the
/// `CDP/switch` row recorded when the probe is switched on.
#[test]
fn Fn() {

	let Main = "ws://127.0.0.1:9229/devtools/page/1";

	let ExtHost = "ws://127.0.0.1:9230/devtools/page/2";

	let Context = Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9229,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Path::new("/water"),
	};

	let Target = vec![Main.to_string(), ExtHost.to_string()];

	let Drained = vec![
		(
			Main.to_string(),

			serde_json::to_string(&vec![crate::Support::EventRow::Fn(
				"CDP/switch",

				1,
			)])
			.unwrap(),
		),

		(
			ExtHost.to_string(),

			serde_json::to_string(&vec![
				crate::Support::EventRow::Fn("CDP/switch", 2),

				crate::Support::EventRow::Fn(
					"VSCodeAPI/commands/executeCommand",

					2,
				),
			])
			.unwrap(),
		),
	];

	let Value = Events::Fn::Fn(&Context, &Target, &Drained);

	assert!(
		Value["counts"][Main].as_u64().unwrap_or(0) > 0,

		"main target count was zero"
	);

	let DrainedRows = Value["drained"].as_array().unwrap();

	assert_eq!(DrainedRows.len(), 2);

	for Row in DrainedRows {
		let Target = Row["target"].as_str().unwrap();

		assert!(
			Row["events"]
				.as_array()
				.unwrap()
				.iter()
				.any(|Event| Event["Port"].as_str() == Some("CDP/switch")),

			"target {} did not record CDP/switch",

			Target
		);
	}
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use Harness::Harness::{
	Activate,
	CDP,
	Child,
	Environment,
	Events,
	ExtHost,
	Home,
	Launch,
	Live,
	Logs,
	Probe,
	Ready,
	Server,
	Supervisor,
	Synthetic,
	Validate,
};
