//! # Harness::Test::Harness::Support::EditorTree: EditorTree

//! ## Contract
//!
//! - Leaf `Support::EditorTree` of `Harness::Test::Harness`; the parent router
//!   contract applies.

/// Creates a temp Editor tree with `src/` and an empty `package.json`.
pub fn Fn() -> tempfile::TempDir {
	let Root = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(Root.path().join("src")).unwrap();

	std::fs::write(Root.path().join("package.json"), "{}").unwrap();

	Root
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
