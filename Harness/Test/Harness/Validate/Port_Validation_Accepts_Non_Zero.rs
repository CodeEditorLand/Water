//! # Harness::Test::Harness::Validate::Port_Validation_Accepts_Non_Zero: Port_Validation_Accepts_Non_Zero
//!
//! ## Contract
//!
//! - Leaf `Validate::Port_Validation_Accepts_Non_Zero` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Validate::Port` refuses `0` and accepts `1..=65535`.
#[test]
fn Fn() {
	assert_eq!(Validate::Port(0), Err("Port_Invalid".into()));

	assert!(Validate::Port(1).is_ok());

	assert!(Validate::Port(65535).is_ok());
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
