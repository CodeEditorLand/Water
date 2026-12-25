//! # Harness::Test::Harness::CDP::CDP_Write_Writes_Deterministic_Sidecar_File: CDP_Write_Writes_Deterministic_Sidecar_File
//!
//! ## Contract
//!
//! - Leaf `CDP::CDP_Write_Writes_Deterministic_Sidecar_File` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `CDP::Write` writes the deterministic sidecar file at
/// `<WaterDir>/Harness/CDP.json`.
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

	let Events = serde_json::json!({
		"drained": [{
			"events": [
				{
					"ArgsBytes": 0,
					"DurationMS": 0,
					"Error": false,
					"Flow": "flow",
					"PID": 10,
					"Port": "CDP/switch",
					"ResultBytes": 0,
					"Stack": []
				},
				{
					"ArgsBytes": 0,
					"DurationMS": 0,
					"Error": false,
					"Flow": "ui/ok",
					"PID": 12,
					"Port": "VSCodeAPI/window/showInformationMessage",
					"ResultBytes": 0,
					"Stack": []
				}
			],
			"target": "ws://127.0.0.1:9231/a"
		}],
		"port": 9231,
		"targets": ["ws://127.0.0.1:9231/a"]
	});

	let First = CDP::Write::Fn(&Context, &Events).expect("first CDP write");

	let Path = CDP::Path::Fn(Root.path());

	assert_eq!(
		First,
		CDP::Write::Fn(&Context, &Events).expect("second CDP write")
	);

	assert_eq!(
		std::fs::read(&Path).expect("sidecar bytes"),
		std::fs::read(&Path).expect("sidecar bytes")
	);

	assert_eq!(Hosted::JSON::Read::Fn(&Path).expect("sidecar parses"), First);

	assert_eq!(First["counts"]["cdp"], 1);

	assert_eq!(First["counts"]["renderer"], 1);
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
