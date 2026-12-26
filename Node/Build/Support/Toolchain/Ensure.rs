//! # Node::Build::Support::Toolchain::Ensure: create a directory

pub(in crate::Build) fn Fn(Dir:&Path) -> Result<(), String> {

	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}

use std::path::Path;
