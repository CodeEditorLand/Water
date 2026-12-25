//! # Harness::Test::Harness::Process::Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness: Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness
//!
//! ## Contract
//!
//! - Leaf `Process::Logs_Capture_Copies_ExtHost_And_Server_Logs_Into_Harness`
//!   of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Logs::Capture` copies ExtHost and server remote logs into the
/// harness directory.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let LogsDir =
		Root.path().join("Harness").join("Server").join("User").join("logs");

	let Run = LogsDir.join("20260101T000000");

	std::fs::create_dir_all(&Run).unwrap();

	std::fs::write(LogsDir.join("remoteexthost.log"), "ext").unwrap();

	std::fs::write(Run.join("remoteagent.log"), "agent").unwrap();

	Logs::Capture(Root.path()).unwrap();

	let Harness = Root.path().join("Harness");

	assert_eq!(
		std::fs::read_to_string(Harness.join("ExtHost.log")).unwrap(),
		"ext"
	);

	assert_eq!(
		std::fs::read_to_string(Harness.join("Server.Remote.log")).unwrap(),
		"agent"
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
