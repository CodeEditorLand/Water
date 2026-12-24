//! # Node::Build::Support::Tool::Ninja_Available: whether ninja is on PATH

use std::process::Command;

pub(in crate::Build) fn Fn() -> bool {
	Command::new("ninja")
		.arg("--version")
		.output()
		.map(|Out| Out.status.success())
		.unwrap_or(false)
}
