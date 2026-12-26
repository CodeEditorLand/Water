//! # Harness::Test::Harness::Validate::Port_Zero_Is_Refused_Before_Editor: Port_Zero_Is_Refused_Before_Editor
//!
//! ## Contract
//!
//! - Leaf `Validate::Port_Zero_Is_Refused_Before_Editor` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves port `0` is refused as `Port_Invalid` before the Editor is checked.
#[tokio::test]
async fn Fn() {

	let Water = tempfile::tempdir().unwrap();

	assert_eq!(
		Harness::Harness::Fn(
			&Water.path().join("no-editor-here"),

			Water.path(),

			0
		)
		.await
		.unwrap_err(),

		"Port_Invalid"
	);
}

use std::{
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use Harness::Harness::{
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
