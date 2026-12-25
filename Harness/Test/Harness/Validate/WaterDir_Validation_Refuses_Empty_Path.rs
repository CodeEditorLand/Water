//! # Harness::Test::Harness::Validate::WaterDir_Validation_Refuses_Empty_Path: WaterDir_Validation_Refuses_Empty_Path
//!
//! ## Contract
//!
//! - Leaf `Validate::WaterDir_Validation_Refuses_Empty_Path` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Validate::WaterDir` refuses an empty path.
#[test]
fn Fn() {
	assert_eq!(
		Validate::WaterDir::Fn(Path::new("")),
		Err("WaterDir_Invalid".into())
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
