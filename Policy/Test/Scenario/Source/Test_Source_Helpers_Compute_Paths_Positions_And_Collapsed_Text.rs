//! # Policy::Test::Scenario::Source::Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text: Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text
//!
//! ## Contract
//!
//! - Leaf `Source::Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text` of `Policy::Test::Scenario`; the parent router contract applies.

/// Proves the shared `Test_Source` helpers compute paths, positions and
/// collapsed text.
#[test]
fn Fn() {
	let Editor = Path::new("/tmp/Editor");

	let Root = ::Policy::Test_Source::Root(Editor);

	assert_eq!(
		Root,
		Editor
			.join("src")
			.join("vs")
			.join("workbench")
			.join("api")
			.join("test")
	);

	assert_eq!(
		::Policy::Test_Source::Relative::Fn(
			Editor,
			&Root.join("Sample.test.ts")
		),
		"src/vs/workbench/api/test/Sample.test.ts"
	);

	assert_eq!(::Policy::Test_Source::Position::Fn("ab\ncd\n", 0), (1, 1));

	assert_eq!(::Policy::Test_Source::Position::Fn("ab\ncd\n", 3), (2, 1));

	assert_eq!(::Policy::Test_Source::Position::Fn("ab\ncd\n", 4), (2, 2));

	assert_eq!(::Policy::Test_Source::Collapsed::Fn(" a \n\t b ", 0, 8), "a b");
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
