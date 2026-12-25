//! # Harness::Test::Harness::CDP::CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest: CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest
//!
//! ## Contract
//!
//! - Leaf `CDP::CDP_Splits_CDP_And_Renderer_Rows_With_Sorted_Targets_And_Digest` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `CDP::Fn` keeps only `CDP` and `Renderer` rows, sorts and dedupes
/// targets, and digests the compact events array.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Context = Events::Context::Struct {
		Editor:Path::new("/editor"),

		Installed:0,

		Port:9231,

		ServerRoot:Path::new("/server"),

		Synthetic:None,

		WaterDir:Root.path(),
	};

	let Row = |Port:&str, Flow:&str, PID:u32| {
		serde_json::json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": PID,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Events = serde_json::json!({
		"drained": [
			{
				"events": [
					Row("CDP/switch", "flow", 10),
					Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
					Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
					Row("Node/fs/readFileSync", "flow", 10)
				],
				"target": "ws://127.0.0.1:9231/a"
			},
			{
				"events": [Row("Shock/Drain", "cdp/2", 20)],
				"target": "ws://127.0.0.1:63123/b"
			}
		],
		"port": 9231,
		"targets": [
			"ws://127.0.0.1:9231/a",
			"ws://127.0.0.1:63123/b",
			"ws://127.0.0.1:9231/a"
		]
	});

	let Value = CDP::Fn::Fn(&Context, &Events).expect("CDP split");

	assert_eq!(Value["counts"]["cdp"], 2);

	assert_eq!(Value["counts"]["renderer"], 1);

	assert_eq!(Value["counts"]["events"], 3);

	assert_eq!(Value["port"], 9231);

	assert_eq!(
		Value["waterDir"].as_str(),
		Some(Root.path().to_string_lossy().to_string().as_str())
	);

	assert_eq!(
		Value["targets"],
		serde_json::json!(["ws://127.0.0.1:63123/b", "ws://127.0.0.1:9231/a"])
	);

	let Items = Value["events"].as_array().expect("events array");

	assert_eq!(Items.len(), 3);

	assert_eq!(Items[0]["Port"], "CDP/switch");

	assert_eq!(Items[1]["Port"], "VSCodeAPI/window/showInformationMessage");

	assert_eq!(Items[2]["Port"], "Shock/Drain");

	assert_eq!(
		Value["digest"].as_str(),
		Some(
			Hosted::Digest::Bytes::Fn(
				serde_json::to_string(Items)
					.expect("compact events")
					.as_bytes()
			)
			.as_str()
		)
	);

	assert_eq!(
		CDP::Fn::Fn(&Context, &Events).expect("repeat CDP split"),
		Value
	);
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use ::Harness::Harness::{
	self,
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
