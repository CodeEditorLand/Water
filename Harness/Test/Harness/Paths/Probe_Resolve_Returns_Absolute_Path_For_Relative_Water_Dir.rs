//! # Harness::Test::Harness::Paths::Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir: Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir
//!
//! ## Contract
//!
//! - Leaf `Paths::Probe_Resolve_Returns_Absolute_Path_For_Relative_Water_Dir`
//!   of `Harness::Test::Harness`; the parent router contract applies.

/// Proves a relative `WaterDir` resolves to an absolute canonical probe path.
#[test]
fn Fn() {
	let Cwd = std::env::current_dir().unwrap();

	let Root = tempfile::Builder::new()
		.prefix(".probe-relative-")
		.tempdir_in(&Cwd)
		.unwrap();

	std::fs::create_dir_all(Root.path().join("debug")).unwrap();

	let ProbeFile = Root.path().join("debug/probe.node");

	std::fs::write(&ProbeFile, "x").unwrap();

	let Resolved = Probe::Resolve_With::Fn(
		Root.path().strip_prefix(&Cwd).unwrap(),
		"",
		&Cwd.join("missing-probe.node"),
	)
	.unwrap();

	assert!(Path::new(&Resolved).is_absolute());

	assert_eq!(
		Resolved,
		std::fs::canonicalize(&ProbeFile).unwrap().to_string_lossy()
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
