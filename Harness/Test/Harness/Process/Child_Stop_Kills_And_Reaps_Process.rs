//! # Harness::Test::Harness::Process::Child_Stop_Kills_And_Reaps_Process: Child_Stop_Kills_And_Reaps_Process
//!
//! ## Contract
//!
//! - Leaf `Process::Child_Stop_Kills_And_Reaps_Process` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Child::Guard::Stop` kills and reaps a process and is idempotent.
#[cfg(unix)]
#[test]
fn Fn() {
	let Ok(Spawned) = Command::new("sleep")
		.arg("30")
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.spawn()
	else {
		return;
	};

	let PID = Spawned.id();

	let mut Guard = Child::Guard::New::Fn(Spawned);

	assert_eq!(Guard.ID(), Some(PID));

	assert!(Guard.Try_Wait().unwrap().is_none());

	Guard.Stop().unwrap();

	assert_eq!(Guard.ID(), None);

	assert!(
		!Command::new("kill")
			.args(["-0", &PID.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"process {} survived Stop",
		PID
	);

	assert!(Guard.Stop().is_ok());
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
