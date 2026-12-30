//! # Harness::Test::Harness::Validate::Missing_Editor_Is_Refused: Missing_Editor_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Validate::Missing_Editor_Is_Refused` of `Harness::Test::Harness`;
//!   the parent router contract applies.

/// Proves a missing Editor directory is refused as `Editor_Missing`.
#[tokio::test]
async fn Fn() {

	let Water = tempfile::tempdir().unwrap();

	assert_eq!(
		Harness::Harness::Fn(
			&Water.path().join("no-editor-here"),

			Water.path(),

			9333
		)
		.await
		.unwrap_err(),

		"Editor_Missing"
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
