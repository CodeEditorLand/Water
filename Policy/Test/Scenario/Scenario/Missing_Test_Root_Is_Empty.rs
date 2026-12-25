//! # Policy::Test::Scenario::Scenario::Missing_Test_Root_Is_Empty: Missing_Test_Root_Is_Empty
//!
//! ## Contract
//!
//! - Leaf `Scenario::Missing_Test_Root_Is_Empty` of `Policy::Test::Scenario`;
//!   the parent router contract applies.

/// Proves an Editor without the API test root yields no scenarios.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Editor = Root.path().join("Editor");

	std::fs::create_dir_all(&Editor).expect("create editor");

	assert!(::Policy::Scenario::Fn::Fn(&Editor).expect("empty").is_empty());

	assert!(::Policy::Test_Source::Files::Fn(&Editor).is_empty());
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
