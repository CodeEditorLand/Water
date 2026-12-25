//! # Harness::Test::Harness::Validate::Editor_Validation_Accepts_A_Tree: Editor_Validation_Accepts_A_Tree
//!
//! ## Contract
//!
//! - Leaf `Validate::Editor_Validation_Accepts_A_Tree` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Validate::Editor` accepts a tree with `src/` and refuses a missing
/// path.
#[test]
fn Fn() {
	let Editor = crate::Support::EditorTree::Fn();

	assert!(Validate::Editor::Fn(Editor.path()).is_ok());

	assert_eq!(
		Validate::Editor::Fn(Path::new("/nonexistent-editor-xyz")),
		Err("Editor_Missing".into())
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
