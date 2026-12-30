//! # Node::Test::Build::Support::Repo::Write: Write

//! ## Contract
//!
//! - Leaf `Support::Repo::Write` of `Node::Test::Build`; the parent router
//!   contract applies.

/// Writes `Text` to `Rel` under `Dir`, creating parent directories.
pub fn Fn(Dir:&Path, Rel:&str, Text:&str) {

	let Target = Dir.join(Rel);

	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).expect("create parent");
	}

	std::fs::write(&Target, Text).expect("write fixture file");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
