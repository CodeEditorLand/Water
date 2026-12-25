//! # Harness::Test::Harness::Paths::Environment_Directory_Is_Under_Water_Dir: Environment_Directory_Is_Under_Water_Dir
//!
//! ## Contract
//!
//! - Leaf `Paths::Environment_Directory_Is_Under_Water_Dir` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Environment::Directory` resolves to
/// `<Water>/Harness/Environment/production`.
#[test]
fn Fn() {
	assert_eq!(
		Environment::Directory::Fn(Path::new("/water")),
		PathBuf::from("/water/Harness/Environment/production")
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
