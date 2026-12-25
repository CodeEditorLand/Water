//! # Harness::Test::Harness::Server::Server_Reusable_Resolves_Rest_Target_Tree: Server_Reusable_Resolves_Rest_Target_Tree
//!
//! ## Contract
//!
//! - Leaf `Server::Server_Reusable_Resolves_Rest_Target_Tree` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Server::Reusable` finds a tree under
/// `<Rest>/Target/Microsoft/VSCode` unless `WATER_REBUILD=1`.
#[test]
fn Fn() {
	if std::env::var("WATER_REBUILD").ok().as_deref() == Some("1") {
		return;
	}

	let Base = tempfile::tempdir().unwrap();

	let RestRoot = Base.path().join("Rest");

	let Tree = RestRoot.join("Target/Microsoft/VSCode");

	std::fs::create_dir_all(&Tree).unwrap();

	std::fs::write(Tree.join("serve.js"), "//").unwrap();

	std::fs::write(Tree.join("extensions.manifest.json"), "{}").unwrap();

	assert!(Server::Tree::Reusable::Fn(&RestRoot));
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
