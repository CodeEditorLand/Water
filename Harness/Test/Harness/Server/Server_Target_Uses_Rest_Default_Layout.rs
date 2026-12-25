//! # Harness::Test::Harness::Server::Server_Target_Uses_Rest_Default_Layout: Server_Target_Uses_Rest_Default_Layout
//!
//! ## Contract
//!
//! - Leaf `Server::Server_Target_Uses_Rest_Default_Layout` of
//!   `Harness::Test::Harness`; the parent router contract applies.

/// Proves `Server::Target` ends in `Target/Microsoft/VSCode`.
#[test]
fn Fn() {
	assert!(
		Server::Tree::Target::Fn(Path::new("/rest"))
			.ends_with("Target/Microsoft/VSCode")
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
