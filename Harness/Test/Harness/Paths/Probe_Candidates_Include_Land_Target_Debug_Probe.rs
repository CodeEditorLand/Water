//! # Harness::Test::Harness::Paths::Probe_Candidates_Include_Land_Target_Debug_Probe: Probe_Candidates_Include_Land_Target_Debug_Probe
//!
//! ## Contract
//!
//! - Leaf `Paths::Probe_Candidates_Include_Land_Target_Debug_Probe` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves probe candidates start with Water `probe.node` and
/// `debug/probe.node` and include the Land debug probe.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Candidates = Probe::Candidates::Fn(Root.path());

	assert_eq!(Candidates[0], Root.path().join("probe.node"));

	assert_eq!(Candidates[1], Root.path().join("debug/probe.node"));

	assert!(Candidates[2].ends_with("Target/debug/probe.node"));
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
