//! # Harness::Test::Harness::Paths::Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback: Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback
//!
//! ## Contract
//!
//! - Leaf `Paths::Probe_Resolve_Prefers_Given_Then_Water_Dir_Then_Land_Fallback` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves probe resolution prefers a given path, then Water-dir candidates,
/// then the Land fallback.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Missing = Root.path().join("missing-probe.node");

	assert_eq!(
		Probe::Resolve_With::Fn(Root.path(), "  ", &Missing),
		Err("Probe_Missing".into())
	);

	assert_eq!(
		Probe::Resolve_With::Fn(Root.path(), " /abs/probe.node ", &Missing)
			.unwrap(),
		"/abs/probe.node"
	);

	let Fallback = tempfile::tempdir().unwrap();

	let LandProbe = Fallback.path().join("Target/debug/probe.node");

	std::fs::create_dir_all(LandProbe.parent().unwrap()).unwrap();

	std::fs::write(&LandProbe, "x").unwrap();

	assert_eq!(
		Probe::Resolve_With::Fn(Root.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(&LandProbe).unwrap().to_string_lossy()
	);

	std::fs::write(Root.path().join("probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With::Fn(Root.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(Root.path().join("probe.node"))
			.unwrap()
			.to_string_lossy()
	);

	let Debug = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Debug.path().join("debug")).unwrap();

	std::fs::write(Debug.path().join("debug/probe.node"), "x").unwrap();

	assert_eq!(
		Probe::Resolve_With::Fn(Debug.path(), "", &LandProbe).unwrap(),
		std::fs::canonicalize(Debug.path().join("debug/probe.node"))
			.unwrap()
			.to_string_lossy()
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
