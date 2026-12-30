//! # Policy::Test::Scenario::Scenario::Real_Editor_Scenarios_Are_Sorted_And_Spanned: Real_Editor_Scenarios_Are_Sorted_And_Spanned
//!
//! ## Contract
//!
//! - Leaf `Scenario::Real_Editor_Scenarios_Are_Sorted_And_Spanned` of
//!   `Policy::Test::Scenario`; the parent router contract applies.

/// Proves the real VS Code test tree yields sorted, deduplicated rows with
/// exact spans and valid positions.
#[test]
fn Fn() {

	let Editor = crate::Support::Editor::Fn();

	let Rows = Policy::Scenario::Fn::Fn(&Editor).expect("real scenarios");

	assert!(Rows.len() > 1000, "expected many scenarios, got {}", Rows.len());

	assert!(Rows.iter().any(|Row| Row.Kind == "suite"));

	assert!(Rows.iter().any(|Row| Row.Kind == "test"));

	assert!(Rows.iter().all(|Row| !Row.Skip && !Row.Only));

	let mut Sorted = Rows.clone();

	Sorted.sort_by(|Left, Right| {
		(&Left.File, Left.Start, &Left.Kind, &Left.Name).cmp(&(
			&Right.File,

			Right.Start,

			&Right.Kind,

			&Right.Name,
		))
	});

	Sorted.dedup_by(|Left, Right| {
		Left.File == Right.File
			&& Left.Start == Right.Start
			&& Left.Kind == Right.Kind
			&& Left.Name == Right.Name
	});

	assert_eq!(Rows, Sorted, "rows must be sorted and deduplicated");

	for Row in Rows.iter() {
		assert!(
			Row.File.starts_with("src/vs/workbench/api/test/"),

			"unexpected file {}",

			Row.File
		);

		assert!(Row.File.ends_with(".ts"), "unexpected file {}", Row.File);

		assert!(Row.Line >= 1 && Row.Column >= 1);

		assert!(Row.Start < Row.End);

		let Source = std::fs::read_to_string(Editor.join(&Row.File))
			.expect("read source");

		let Slice = Source
			.get(Row.Start as usize..Row.End as usize)
			.expect("span within source");

		assert!(
			Slice.starts_with("suite") || Slice.starts_with("test"),

			"unexpected span text in {}: {Slice}",

			Row.File
		);
	}
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
