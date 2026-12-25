//! # Harness::Test::Harness::Process::Supervisor_Store_Open_Returns_Empty_Mark: Supervisor_Store_Open_Returns_Empty_Mark
//!
//! ## Contract
//!
//! - Leaf `Process::Supervisor_Store_Open_Returns_Empty_Mark` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves the supervisor opens the durable store under `WaterDir` and reports
/// the empty last mark on a fresh directory.
#[test]
fn Fn() {
	let Dir = tempfile::tempdir().unwrap();

	let (Store, Mark) =
		Supervisor::Store_Open::Fn(Dir.path()).expect("store opens");

	assert!(Mark.is_none());

	assert_eq!(Store.lock().unwrap().Count_All(), 0);

	assert!(Dir.path().join("Harness/Events.redb").is_file());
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
