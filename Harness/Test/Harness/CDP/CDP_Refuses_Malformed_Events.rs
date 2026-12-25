//! # Harness::Test::Harness::CDP::CDP_Refuses_Malformed_Events: CDP_Refuses_Malformed_Events
//!
//! ## Contract
//!
//! - Leaf `CDP::CDP_Refuses_Malformed_Events` of `Harness::Test::Harness`; the
//!   parent router contract applies.

/// Proves `CDP::Fn` refuses an events document without `drained`.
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

	let Error = CDP::Fn::Fn(&Context, &serde_json::json!({ "events": [] }))
		.expect_err("malformed events");

	assert!(Error.contains("expected drained events"), "unexpected: {Error}");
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
