//! # Harness::Test::Harness::Activate::Activate_File_URI_Emits_Forward_Slash_URI_Components: Activate_File_URI_Emits_Forward_Slash_URI_Components
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_File_URI_Emits_Forward_Slash_URI_Components` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::File_URI::Fn` emits URI-shaped components on every
/// host: a rooted forward-slash `path` and a `file://` `external` URL.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().unwrap();

	let Dir = Root.path().join("Harness").join("Server");

	std::fs::create_dir_all(&Dir).unwrap();

	let URI = Activate::Data::File_URI::Fn(&Dir);

	let Path_Text = URI["path"].as_str().expect("path");

	let External = URI["external"].as_str().expect("external");

	assert_eq!(URI["scheme"], "file");

	assert_eq!(URI["$mid"], 1);

	assert!(Path_Text.starts_with('/'), "URI path must be rooted: {Path_Text}");

	assert!(
		!Path_Text.contains('\\'),

		"URI path must use forward slashes: {Path_Text}"
	);

	assert!(
		External.starts_with("file://"),

		"external must be a file URL: {External}"
	);

	assert!(
		!External.contains('\\'),

		"external must use forward slashes: {External}"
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
