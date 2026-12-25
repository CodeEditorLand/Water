//! # Harness::Test::Harness::Server::Server_Reusable_Tree_Requires_Entry_And_Manifest: Server_Reusable_Tree_Requires_Entry_And_Manifest
//!
//! ## Contract
//!
//! - Leaf `Server::Server_Reusable_Tree_Requires_Entry_And_Manifest` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Server::Reusable_Tree` requires both an entry and
/// `extensions.manifest.json`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	assert!(!Server::Tree::Reusable_Tree::Fn(Root.path()));

	std::fs::write(Root.path().join("serve.js"), "//").unwrap();

	assert!(!Server::Tree::Reusable_Tree::Fn(Root.path()));

	std::fs::write(Root.path().join("extensions.manifest.json"), "{}").unwrap();

	assert!(Server::Tree::Reusable_Tree::Fn(Root.path()));

	let OutOnly = tempfile::tempdir().unwrap();

	std::fs::create_dir_all(OutOnly.path().join("out")).unwrap();

	std::fs::write(OutOnly.path().join("out/server-main.js"), "//").unwrap();

	std::fs::write(OutOnly.path().join("extensions.manifest.json"), "{}")
		.unwrap();

	assert!(Server::Tree::Reusable_Tree::Fn(OutOnly.path()));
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
