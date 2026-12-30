//! # Harness::Test::Harness::Validate::Editor_Without_Package_JSON_Is_Refused: Editor_Without_Package_JSON_Is_Refused
//!
//! ## Contract
//!
//! - Leaf `Validate::Editor_Without_Package_JSON_Is_Refused` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves an Editor without `package.json` is refused as
/// `Editor_Package_Missing`.
#[tokio::test]
async fn Fn() {

	let Editor = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Editor.path().join("src")).unwrap();

	assert_eq!(
		Harness::Harness::Fn(
			Editor.path(),

			tempfile::tempdir().unwrap().path(),

			9333
		)
		.await
		.unwrap_err(),

		"Editor_Package_Missing"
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
