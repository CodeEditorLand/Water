//! # Policy::Test::Scenario: VS Code test scenario metadata contract
//!
//! ## Contract
//!
//! - `Collects_Suite_And_Test_Literals_With_Skip_And_Only` proves literal
//!   `suite`/`test` titles, template literals without interpolation,
//!   `.skip`/`.only` flags, dynamic-title exclusion and source spans.
//! - `Refuses_Unparsable_Test_File` and `Missing_Test_Root_Is_Empty` prove the
//!   refusal and empty-discovery boundaries.
//! - `Real_Editor_Scenarios_Are_Sorted_And_Spanned` proves the real VS Code
//!   test tree yields sorted, deduplicated rows with exact byte spans.
//! - `Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text` proves
//!   the shared discovery and span helpers.
//!
//! ## Limits
//!
//! - Metadata only: scenarios are parsed, never executed.
//! - Synthetic fixtures cover `.skip`/`.only`; the real VS Code tree has none.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

use tempfile::TempDir;

/// Returns the real VS Code Editor dependency root.
fn Editor() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

/// Builds a temporary Editor with one `Sample.test.ts` under the API test
/// root.
fn Fixture(Source:&str) -> TempDir {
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

/// Proves literal suite/test rows, template titles, skip/only flags and
/// dynamic-title exclusion.
#[test]
fn Collects_Suite_And_Test_Literals_With_Skip_And_Only() {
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

	let Root = Fixture(Source);

	let Editor = Root.path().join("Editor");

	let Rows = ::Policy::Scenario::Fn(&Editor).expect("scenarios");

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

	let Second = ::Policy::Scenario::Fn(&Editor).expect("second scenarios");

	assert_eq!(Rows, Second);
}

/// Proves an unparsable test file is refused with its path.
#[test]
fn Refuses_Unparsable_Test_File() {

	let Root = Fixture("suite('broken', () => {\n");

	let Editor = Root.path().join("Editor");

	let Error = ::Policy::Scenario::Fn(&Editor).expect_err("parse refusal");

	assert!(Error.contains("Sample.test.ts"), "unexpected error: {Error}");

	assert!(Error.contains("parse errors"), "unexpected error: {Error}");
}

/// Proves an Editor without the API test root yields no scenarios.
#[test]
fn Missing_Test_Root_Is_Empty() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Editor = Root.path().join("Editor");

	std::fs::create_dir_all(&Editor).expect("create editor");

	assert!(::Policy::Scenario::Fn(&Editor).expect("empty").is_empty());

	assert!(::Policy::Test_Source::Files(&Editor).is_empty());
}

/// Proves the real VS Code test tree yields sorted, deduplicated rows with
/// exact spans and valid positions.
#[test]
fn Real_Editor_Scenarios_Are_Sorted_And_Spanned() {

	let Editor = Editor();

	let Rows = ::Policy::Scenario::Fn(&Editor).expect("real scenarios");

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

/// Proves the shared `Test_Source` helpers compute paths, positions and
/// collapsed text.
#[test]
fn Test_Source_Helpers_Compute_Paths_Positions_And_Collapsed_Text() {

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
		::Policy::Test_Source::Relative(Editor, &Root.join("Sample.test.ts")),

		"src/vs/workbench/api/test/Sample.test.ts"
	);

	assert_eq!(::Policy::Test_Source::Position("ab\ncd\n", 0), (1, 1));

	assert_eq!(::Policy::Test_Source::Position("ab\ncd\n", 3), (2, 1));

	assert_eq!(::Policy::Test_Source::Position("ab\ncd\n", 4), (2, 2));

	assert_eq!(::Policy::Test_Source::Collapsed(" a \n\t b ", 0, 8), "a b");
}
