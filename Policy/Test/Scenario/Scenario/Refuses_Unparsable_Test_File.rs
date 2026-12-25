//! # Policy::Test::Scenario::Scenario::Refuses_Unparsable_Test_File: Refuses_Unparsable_Test_File
//!
//! ## Contract
//!
//! - Leaf `Scenario::Refuses_Unparsable_Test_File` of `Policy::Test::Scenario`;
//!   the parent router contract applies.

/// Proves an unparsable test file is refused with its path.
#[test]
fn Fn() {
	let Root = crate::Support::Fixture::Fn("suite('broken', () => {\n");

	let Editor = Root.path().join("Editor");

	let Error = ::Policy::Scenario::Fn::Fn(&Editor).expect_err("parse refusal");

	assert!(Error.contains("Sample.test.ts"), "unexpected error: {Error}");

	assert!(Error.contains("parse errors"), "unexpected error: {Error}");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
