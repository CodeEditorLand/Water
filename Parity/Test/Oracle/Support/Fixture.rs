//! # Parity::Test::Oracle::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Parity::Test::Oracle`; the parent router
//!   contract applies.

/// Builds a temporary Editor with one API test file and an empty Water
/// directory.
pub fn Fn() -> (TempDir, PathBuf, PathBuf) {

	let Root = tempfile::tempdir().expect("temp dir");

	let Editor = Root.path().join("Editor");

	let Test = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("test");

	std::fs::create_dir_all(&Test).expect("create test root");

	std::fs::write(Test.join("Sample.test.ts"), crate::Support::SOURCE::Const)
		.expect("write test file");

	let Water = Root.path().join("Water");

	std::fs::create_dir_all(&Water).expect("create water dir");

	(Root, Editor, Water)
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
