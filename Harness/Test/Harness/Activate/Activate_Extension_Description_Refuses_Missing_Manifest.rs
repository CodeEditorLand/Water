//! # Harness::Test::Harness::Activate::Activate_Extension_Description_Refuses_Missing_Manifest: Activate_Extension_Description_Refuses_Missing_Manifest
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_Extension_Description_Refuses_Missing_Manifest`
//!   of `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::Extension_Description::Fn` refuses a missing
/// manifest as `Synthetic_Manifest_Missing` and invalid JSON as
/// `Synthetic_Manifest_Invalid`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	assert_eq!(
		Activate::Data::Extension_Description::Fn(Root.path()).unwrap_err(),
		"Synthetic_Manifest_Missing"
	);

	std::fs::write(Root.path().join("package.json"), "not-json").unwrap();

	assert_eq!(
		Activate::Data::Extension_Description::Fn(Root.path()).unwrap_err(),
		"Synthetic_Manifest_Invalid"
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
