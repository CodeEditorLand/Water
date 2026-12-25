//! # Harness::Test::Harness::Activate::Activate_File_Uri_Emits_Forward_Slash_Uri_Components: Activate_File_Uri_Emits_Forward_Slash_Uri_Components
//!
//! ## Contract
//!
//! - Leaf `Activate::Activate_File_Uri_Emits_Forward_Slash_Uri_Components` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Activate::Data::File_Uri::Fn` emits URI-shaped components on every
/// host: a rooted forward-slash `path` and a `file://` `external` URL.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	let Dir = Root.path().join("Harness").join("Server");

	std::fs::create_dir_all(&Dir).unwrap();

	let Uri = Activate::Data::File_Uri::Fn(&Dir);

	let Path_Text = Uri["path"].as_str().expect("path");

	let External = Uri["external"].as_str().expect("external");

	assert_eq!(Uri["scheme"], "file");

	assert_eq!(Uri["$mid"], 1);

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
