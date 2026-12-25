//! # Harness::Test::Harness::Server::Server_Entry_Prefers_Serve_Then_Server_Main: Server_Entry_Prefers_Serve_Then_Server_Main
//!
//! ## Contract
//!
//! - Leaf `Server::Server_Entry_Prefers_Serve_Then_Server_Main` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Server::Entry` refuses a missing entry and prefers `serve.js` over
/// `out/server-main.js`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().unwrap();

	assert_eq!(
		Server::Tree::Entry::Fn(Root.path()).unwrap_err(),
		"Server_Entry_Missing"
	);

	std::fs::create_dir_all(Root.path().join("out")).unwrap();

	std::fs::write(Root.path().join("out/server-main.js"), "//").unwrap();

	assert_eq!(
		Server::Tree::Entry::Fn(Root.path()).unwrap(),
		"out/server-main.js"
	);

	std::fs::write(Root.path().join("serve.js"), "//").unwrap();

	assert_eq!(Server::Tree::Entry::Fn(Root.path()).unwrap(), "serve.js");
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
