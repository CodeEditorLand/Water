//! # Node::Build::Support::Tool::Ccache_Available: whether ccache is on PATH

pub(in crate::Build) fn Fn() -> bool {

	Command::new("ccache")
		.arg("--version")
		.output()
		.map(|Out| Out.status.success())
		.unwrap_or(false)
}

use std::process::Command;
