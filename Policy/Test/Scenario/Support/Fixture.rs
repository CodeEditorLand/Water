//! # Policy::Test::Scenario::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Policy::Test::Scenario`; the parent router
//!   contract applies.

/// Builds a temporary Editor with one `Sample.test.ts` under the API test
/// root.
pub fn Fn(Source:&str) -> TempDir {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root
		.path()
		.join("Editor")
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("test");

	std::fs::create_dir_all(&Dir).expect("create test root");

	std::fs::write(Dir.join("Sample.test.ts"), Source)
		.expect("write test file");

	Root
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
