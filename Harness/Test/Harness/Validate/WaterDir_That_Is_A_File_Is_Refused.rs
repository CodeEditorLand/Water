//! # Harness::Test::Harness::Validate::WaterDir_That_Is_A_File_Is_Refused: WaterDir_That_Is_A_File_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Validate::WaterDir_That_Is_A_File_Is_Refused` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves a file at the Water directory path is refused as `WaterDir_Invalid`.
#[tokio::test]
async fn Fn() {

	let Editor = crate::Support::EditorTree::Fn();

	let Parent = tempfile::tempdir().unwrap();

	let Water = Parent.path().join("not-a-directory");

	std::fs::write(&Water, "file").unwrap();

	assert_eq!(
		Harness::Harness::Fn(Editor.path(), &Water, 9333).await.unwrap_err(),

		"WaterDir_Invalid"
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
