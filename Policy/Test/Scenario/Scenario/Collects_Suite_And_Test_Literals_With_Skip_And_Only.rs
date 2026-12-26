//! # Policy::Test::Scenario::Scenario::Collects_Suite_And_Test_Literals_With_Skip_And_Only: Collects_Suite_And_Test_Literals_With_Skip_And_Only
//!
//! ## Contract
//!
//! - Leaf `Scenario::Collects_Suite_And_Test_Literals_With_Skip_And_Only` of
//!   `Policy::Test::Scenario`; the parent router contract applies.

/// Proves literal suite/test rows, template titles, skip/only flags and
/// dynamic-title exclusion.
#[test]
fn Fn() {

	let Source = "\
suite('Alpha', () => {
	test('runs', () => {});
	test.skip('skipped', () => {});
	test.only('focused', () => {});
});

suite.skip(`Beta`, () => {});

test(\"Gamma\", () => {});

test(`Delta`, () => {});

test(`Interpolated ${Name}`, () => {});
test(Name, () => {});
test('concat' + 'x', () => {});
";

	let Root = crate::Support::Fixture::Fn(Source);

	let Editor = Root.path().join("Editor");

	let Rows = Policy::Scenario::Fn::Fn(&Editor).expect("scenarios");

	let Summary:Vec<(&str, &str, bool, bool, usize, usize)> = Rows
		.iter()
		.map(|Row| {
			(
				Row.Kind.as_str(),

				Row.Name.as_str(),

				Row.Skip,

				Row.Only,

				Row.Line,

				Row.Column,
			)
		})
		.collect();

	assert_eq!(
		Summary,

		vec![
			("suite", "Alpha", false, false, 1, 1),

			("test", "runs", false, false, 2, 2),

			("test", "skipped", true, false, 3, 2),

			("test", "focused", false, true, 4, 2),

			("suite", "Beta", true, false, 7, 1),

			("test", "Gamma", false, false, 9, 1),

			("test", "Delta", false, false, 11, 1),
		]
	);

	for Row in Rows.iter() {
		assert_eq!(Row.File, "src/vs/workbench/api/test/Sample.test.ts");

		assert!(Row.Start < Row.End);

		assert!((Row.End as usize) <= Source.len());

		let Slice = Source
			.get(Row.Start as usize..Row.End as usize)
			.expect("span within source");

		assert!(
			Slice.starts_with("suite") || Slice.starts_with("test"),

			"unexpected span text: {Slice}"
		);

		let Prefix =
			Source.get(..Row.Start as usize).expect("span start within source");

		assert_eq!(Row.Line, Prefix.matches('\n').count() + 1, "line drifted");

		assert_eq!(
			Row.Column,

			Prefix
				.rsplit('\n')
				.next()
				.map(|Each| Each.chars().count() + 1)
				.unwrap_or(1),

			"column drifted"
		);
	}

	assert_eq!(
		Rows,

		Policy::Scenario::Fn::Fn(&Editor).expect("second scenarios")
	);
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
