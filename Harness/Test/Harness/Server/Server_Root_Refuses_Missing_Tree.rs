//! # Harness::Test::Harness::Server::Server_Root_Refuses_Missing_Tree: Server_Root_Refuses_Missing_Tree
//!
//! ## Contract
//!
//! - Leaf `Server::Server_Root_Refuses_Missing_Tree` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Server::Root` refuses a tree without a server root as
/// `Server_Tree_Missing`.
#[test]
fn Fn() {
	assert_eq!(
		Server::Tree::Root::Fn(tempfile::tempdir().unwrap().path())
			.unwrap_err(),
		"Server_Tree_Missing"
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
