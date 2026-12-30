//! # Node::Build::Support::Tool::Ninja_Available: whether ninja is on PATH

pub(in crate::Build) fn Fn() -> bool {

	Command::new("ninja")
		.arg("--version")
		.output()
		.map(|Out| Out.status.success())
		.unwrap_or(false)
}

use std::process::Command;
