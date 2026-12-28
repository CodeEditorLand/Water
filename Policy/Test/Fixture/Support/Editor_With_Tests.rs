//! # Policy::Test::Fixture::Support::Editor_With_Tests: Editor_With_Tests

//! ## Contract
//!
//! - Leaf `Support::Editor_With_Tests` of `Policy::Test::Fixture`; the parent
//!   router contract applies.

/// Adds fixture test files under a synthetic Editor test tree.
pub fn Fn(Root:&Path) -> PathBuf {

	let Editor = crate::Support::Editor::Fn(Root);

	let Tests = Editor.join("src/vs/workbench/api/test");

	fs::create_dir_all(&Tests).expect("api test dir");

	fs::write(
		Tests.join("a.ts"),

		crate::Support::Fixture::Fn("TestCorroborate.ts"),
	)
	.expect("interactive test fixture");

	fs::write(
		Tests.join("b.ts"),

		crate::Support::Fixture::Fn("TestCorroborateNoInteractive.ts"),
	)
	.expect("non-interactive test fixture");

	Editor
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
