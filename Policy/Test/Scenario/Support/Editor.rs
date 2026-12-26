//! # Policy::Test::Scenario::Support::Editor: Editor

//! ## Contract
//!
//! - Leaf `Support::Editor` of `Policy::Test::Scenario`; the parent router
//!   contract applies.

/// Returns the real VS Code Editor dependency root.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
