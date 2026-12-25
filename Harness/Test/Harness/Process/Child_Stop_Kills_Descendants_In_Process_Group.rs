//! # Harness::Test::Harness::Process::Child_Stop_Kills_Descendants_In_Process_Group: Child_Stop_Kills_Descendants_In_Process_Group
//!
//! ## Contract
//!
//! - Leaf `Process::Child_Stop_Kills_Descendants_In_Process_Group` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Child::Guard::Stop` kills descendants in the process group.
#[cfg(unix)]
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let PIDFile = Root.path().join("child.pid");

	let Script = format!("sleep 30 & echo $! > {}; wait", PIDFile.display());

	let Ok(Spawned) = Command::new("sh")
		.arg("-c")
		.arg(&Script)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.process_group(0)
		.spawn()
	else {
		return;
	};

	let mut Guard = Child::Guard::New::Fn(Spawned);

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(5);

	let Descendant = loop {
		if let Ok(Text) = std::fs::read_to_string(&PIDFile) {
			if let Ok(PID) = Text.trim().parse::<i32>() {
				break PID;
			}
		}

		if std::time::Instant::now() >= Deadline {
			panic!("descendant pid file was never written");
		}

		std::thread::sleep(std::time::Duration::from_millis(25));
	};

	assert!(
		Command::new("kill")
			.args(["-0", &Descendant.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"descendant {} was not alive before Stop",
		Descendant
	);

	Guard.Stop().unwrap();

	std::thread::sleep(std::time::Duration::from_millis(100));

	assert!(
		!Command::new("kill")
			.args(["-0", &Descendant.to_string()])
			.stderr(Stdio::null())
			.status()
			.map(|Status| Status.success())
			.unwrap_or(false),
		"descendant {} survived Stop",
		Descendant
	);

	use std::os::unix::process::CommandExt;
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
