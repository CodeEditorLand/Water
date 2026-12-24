//! # Harness::Test::Harness::Paths::Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary: Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary
//!
//! ## Contract
//!
//! - Leaf `Paths::Synthetic_Is_Noop_Without_Schema_And_Refuses_Missing_Dictionary` of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Synthetic::Prepare` is a no-op without `Schema.json` and refuses a
/// missing dictionary as `Dictionary_Missing`.
#[test]
fn Fn() {
	let Water = tempfile::tempdir().unwrap();

	let ServerRoot = tempfile::tempdir().unwrap();

	assert!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap().is_none()
	);

	std::fs::write(Water.path().join("Schema.json"), "{}").unwrap();

	assert_eq!(
		Synthetic::Prepare(Water.path(), ServerRoot.path()).unwrap_err(),
		"Dictionary_Missing"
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
