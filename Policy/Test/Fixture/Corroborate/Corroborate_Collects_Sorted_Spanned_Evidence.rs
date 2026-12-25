//! # Policy::Test::Fixture::Corroborate::Corroborate_Collects_Sorted_Spanned_Evidence: Corroborate_Collects_Sorted_Spanned_Evidence
//!
//! ## Contract
//!
//! - Leaf `Corroborate::Corroborate_Collects_Sorted_Spanned_Evidence` of
//!   `Policy::Test::Fixture`; the parent router contract applies.

/// Proves corroboration keeps interactive, skip and mock rows with spans in
/// interactive files and drops mock rows from files without interactive APIs.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp root");

	let Editor = crate::Support::Editor_With_Tests::Fn(Root.path());

	let Rows = ::Policy::Corroborate::Fn::Fn(&Editor).expect("corroboration");

	assert!(!Rows.is_empty());

	let Kinds:Vec<&str> = Rows.iter().map(|Row| Row.Kind.as_str()).collect();

	assert!(Kinds.contains(&"Interactive"));

	assert!(Kinds.contains(&"Skip"));

	assert!(Kinds.contains(&"Mock"));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Interactive"
			&& Row.Name == "showQuickPick"
	}));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Skip"
			&& Row.Name == "skip"
	}));

	assert!(Rows.iter().any(|Row| {
		Row.File == "src/vs/workbench/api/test/a.ts"
			&& Row.Kind == "Mock"
			&& Row.Name == "MainThreadQuickOpenShape"
	}));

	// The second file has no interactive reference, so only its skip row
	// survives.
	let Second:Vec<&::Policy::Corroborate::Evidence::Struct> = Rows
		.iter()
		.filter(|Row| Row.File == "src/vs/workbench/api/test/b.ts")
		.collect();

	assert_eq!(Second.len(), 1);

	assert_eq!(Second[0].Kind, "Skip");

	assert_eq!(Second[0].Name, "skip");

	for Row in &Rows {
		assert!(Row.Line >= 1 && Row.Column >= 1, "{Row:?}");

		assert!(Row.Start < Row.End, "{Row:?}");

		assert!(!Row.Text.is_empty(), "{Row:?}");

		assert!(!Row.Text.contains('\n'), "{Row:?}");
	}

	for Pair in Rows.windows(2) {
		let Left = (&Pair[0].File, Pair[0].Start, &Pair[0].Kind, &Pair[0].Name);

		let Right =
			(&Pair[1].File, Pair[1].Start, &Pair[1].Kind, &Pair[1].Name);

		assert!(Left < Right, "rows not sorted/deduped: {Left:?} >= {Right:?}");
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::Value;
