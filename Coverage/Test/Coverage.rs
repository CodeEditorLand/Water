//! # Coverage::Test::Coverage: coverage ledger contract
//!
//! ## Contract
//!
//! - Fixture-based tests over temporary Water directories: declared schema
//!   fields/methods union dictionary surfaces, emitted map rows and generated
//!   artifacts, observed normalized events (`Harness`/root) or tile receipts,
//!   sorted gap lists, deterministic output, and Editor parsing through
//!   `Schema` when `schema.json` is absent.
//! - `MUST` fail when a count, list, ordering or output byte drifts between
//!   runs (mechanism: `assert_eq!`/`assert!` panics).
//!
//! ## Limits
//!
//! - Runs against synthetic temporary fixtures only; it does not read a real
//!   vendored Editor tree or run pnpm.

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

use std::{collections::BTreeSet, path::Path};

use serde_json::json;
use tempfile::TempDir;
use ::Coverage::{Coverage, JSON};
use ::Schema::Schema::{Field, Interface, Method, Model};

/// Builds the fixture schema model used by coverage tests.
fn Model() -> Model {
	Model {
		Interfaces:vec![Interface {
			Name:"ILanguageFeaturesService".into(),

			Fields:vec![
				Field {
					Name:"hoverProvider".into(),
					Type:"LanguageFeatureRegistry<HoverProvider>".into(),
					Readonly:true,
				},
				Field {
					Name:"completionProvider".into(),
					Type:"LanguageFeatureRegistry<CompletionItemProvider>"
						.into(),
					Readonly:true,
				},
			],

			Methods:vec![Method {
				Name:"setNotebookTypeResolver".into(),

				Namespace:"ILanguageFeaturesService".into(),

				Signature:"setNotebookTypeResolver(resolver: \
				           NotebookInfoResolver | undefined): void"
					.into(),

				Target:Vec::new(),
			}],
		}],

		Methods:vec![Method {
			Name:"registerHoverProvider".into(),

			Namespace:"languages".into(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
			           provider: HoverProvider): Disposable"
				.into(),

			Target:vec!["registerHoverProvider".into()],
		}],

		API:Vec::new(),
	}
}

/// Writes a typed `schema.json` into `Dir`.
fn Write_Schema(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write(&Dir.join("schema.json"), &Model()).expect("write schema.json");
}

/// Writes `<Dir>/dictionary.json` with exact surfaces (one duplicate to prove
/// deduplication).
fn Write_Dictionary(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write(
		&Dir.join("dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write dictionary.json");
}

/// Writes a `maps/Mountain.json` with exact, fuzzy and none rows.
fn Write_Map(Dir:&Path) {
	let Map = json!({
		"files": [
			{
				"candidate": "registerHoverProvider",
				"file": "LanguageFeature/Hover.rs",
				"manual": "LanguageFeature/Hover",
				"match": "exact",
				"score": 1,
				"surface": "registerHoverProvider",
				"tile": "Mountain/registerHoverProvider"
			},
			{
				"candidate": "VSCodeAPI/languages/registerCompletionItemProvider",
				"file": "LanguageFeature/Completion.rs",
				"manual": "LanguageFeature/Completion",
				"match": "fuzzy",
				"score": 2,
				"surface": "VSCodeAPI/languages/registerCompletionItemProvider",
				"tile": "Mountain/VSCodeAPI/languages/registerCompletionItemProvider"
			},
			{
				"candidate": "",
				"file": "LanguageFeature/Other.rs",
				"manual": "LanguageFeature/Other",
				"match": "none",
				"score": 0,
				"surface": "",
				"tile": ""
			}
		],
		"route": "Mountain"
	});

	let Path = Dir.join("maps").join("Mountain.json");

	std::fs::create_dir_all(Path.parent().expect("maps parent"))
		.expect("create maps dir");

	JSON::Write(&Path, &Map).expect("write Mountain map");
}

/// Writes the generated Water artifact whose keys are schema fields.
fn Write_Generated(Dir:&Path) {
	let Path = Dir
		.join("Generated")
		.join("Water")
		.join("ILanguageFeaturesService.json");

	std::fs::create_dir_all(Path.parent().expect("generated parent"))
		.expect("create generated dir");

	let Map = json!({
		"hoverProvider": "VSCodeAPI/languages/registerHoverProvider"
	});

	JSON::Write(&Path, &Map).expect("write generated artifact");
}

/// Writes a plain events JSON array with `Port` keys.
fn Write_Events(Dir:&Path, Ports:&[&str]) {
	let Items:Vec<serde_json::Value> = Ports
		.iter()
		.map(|Port| {
			json!({
				"ArgsBytes": 0,
				"DurationMS": 0,
				"Error": false,
				"Flow": "flow",
				"Port": Port,
				"ResultBytes": 0,
				"Stack": [Port]
			})
		})
		.collect();

	JSON::Write(&Dir.join("events.json"), &json!(Items))
		.expect("write events.json");
}

/// Writes `<Dir>/Harness/events.json` in the drained shape
/// `{events, drained, targets}`.
fn Write_Events_Harness(Dir:&Path, Ports:&[&str]) {
	let Items:Vec<serde_json::Value> = Ports
		.iter()
		.map(|Port| {
			json!({
				"ArgsBytes": 0,
				"DurationMS": 0,
				"Error": false,
				"Flow": "flow",
				"Port": Port,
				"ResultBytes": 0,
				"Stack": [Port]
			})
		})
		.collect();

	let Path = Dir.join("Harness").join("events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write(
		&Path,

		&json!({
			"drained": [{ "events": Items.clone(), "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness events.json");
}

/// Reads a JSON pointer array into a vector of strings.
fn Strings(Value:&serde_json::Value, Pointer:&str) -> Vec<String> {
	Value
		.pointer(Pointer)
		.and_then(|Item| Item.as_array())
		.expect("array pointer")
		.iter()
		.map(|Item| Item.as_str().expect("string item").to_string())
		.collect()
}

/// Whether `Items` is in non-decreasing order.
fn Sorted(Items:&[String]) -> bool {
	Items.windows(2).all(|Pair| Pair[0] <= Pair[1])
}

/// Checks counts, gap lists, sorted output and the written `coverage.json`.
#[test]
fn Counts_And_Gaps_With_Events() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Generated(&Dir);

	Write_Events(
		&Dir,
		&["completionProvider", "VSCodeAPI/languages/registerHoverProvider"],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),
		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/schemaDeclared").and_then(|Item| Item.as_u64()),
		Some(4)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryDeclared")
			.and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/emitted").and_then(|Item| Item.as_u64()),
		Some(4)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/schemaObserved").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryObserved")
			.and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/unmatched").and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),
		Some(3)
	);

	assert_eq!(
		Strings(&Value, "/declared"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"completionProvider",
			"hoverProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);

	// Fuzzy/none map rows and the ungenerated completion surface stay out.
	assert_eq!(
		Strings(&Value, "/emitted"),
		vec![
			"Mountain/registerHoverProvider",
			"VSCodeAPI/languages/registerHoverProvider",
			"hoverProvider",
			"registerHoverProvider"
		]
	);

	// Observed ports normalize to the declared union (final segment match).
	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["completionProvider", "registerHoverProvider"]
	);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),
		Some(true)
	);

	assert!(Strings(&Value, "/unmatched").is_empty());

	// Gap = declared - emitted - observed.
	assert_eq!(
		Strings(&Value, "/gap/declared"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Strings(&Value, "/gap/emitted"),
		vec![
			"Mountain/registerHoverProvider",
			"VSCodeAPI/languages/registerHoverProvider"
		]
	);

	assert!(Strings(&Value, "/gap/observed").is_empty());

	for Pointer in [
		"/declared",
		"/emitted",
		"/observed",
		"/gap/declared",
		"/gap/emitted",
		"/gap/observed",
	] {
		assert!(Sorted(&Strings(&Value, Pointer)), "{Pointer} not sorted");
	}

	let Written =
		JSON::Read(&Dir.join("coverage.json")).expect("coverage.json parses");

	assert_eq!(Written, Value);
}

/// Checks that `Harness/events.json` wins over root `events.json` and that
/// unmatched ports are kept.
#[test]
fn Harness_Drained_Events_Preferred_And_Normalized() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	let Map = json!({ "files": [], "route": "Mountain" });

	let MapPath = Dir.join("maps").join("Mountain.json");

	std::fs::create_dir_all(MapPath.parent().expect("maps parent"))
		.expect("create maps dir");

	JSON::Write(&MapPath, &Map).expect("write map");

	Write_Events(&Dir, &["completionProvider"]);

	Write_Events_Harness(
		&Dir,
		&[
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/languages/registerHoverProvider",
			"Node/fs/readFileSync",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),
		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/schemaObserved").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryObserved")
			.and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/unmatched").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(Strings(&Value, "/unmatched"), vec!["Node/fs/readFileSync"]);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),
		Some(true)
	);
}

/// Checks schema-first normalization and the separate schema/dictionary
/// observed counts.
#[test]
fn Prefers_Schema_Symbols_Over_Dictionary_Surfaces() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	JSON::Write(
		&Dir.join("dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write dictionary.json");

	Write_Map(&Dir);

	Write_Events(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/fetchTasksExtra",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),
		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/schemaDeclared").and_then(|Item| Item.as_u64()),
		Some(4)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryDeclared")
			.and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/emitted").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/schemaObserved").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryObserved")
			.and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/unmatched").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),
		Some(4)
	);

	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/unmatched"),
		vec!["VSCodeAPI/tasks/fetchTasksExtra"]
	);

	let Schema:BTreeSet<String> =
		BTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BTreeSet<String> = BTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Coverage::Normalize_Preferred(
			"VSCodeAPI/languages/registerHoverProvider",
			&Schema,
			&Dictionary
		),
		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Coverage::Normalize_Preferred(
			"VSCodeAPI/tasks/fetchTasks",
			&Schema,
			&Dictionary
		),
		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Coverage::Normalize_Preferred("Other/fetchTasks", &Schema, &Dictionary),
		Some("fetchTasks".to_string())
	);
}

/// Checks observation from `tiles/**/*.json` when no events file exists.
#[test]
fn Observed_From_Tile_Receipts_When_No_Events() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	let Map = json!({ "files": [], "route": "Mountain" });

	let MapPath = Dir.join("maps").join("Mountain.json");

	std::fs::create_dir_all(MapPath.parent().expect("maps parent"))
		.expect("create maps dir");

	JSON::Write(&MapPath, &Map).expect("write map");

	let TilePath = Dir.join("tiles").join("R3").join("hover.json");

	std::fs::create_dir_all(TilePath.parent().expect("tile parent"))
		.expect("create tiles dir");

	JSON::Write(
		&TilePath,
		&json!({
			"Id": "R3/hoverProvider",
			"Route": "R3",
			"State": "Observed",
			"Surface": "hoverProvider"
		}),
	)
	.expect("write tile receipt");

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),
		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/emitted").and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),
		Some(5)
	);

	assert_eq!(Strings(&Value, "/observed"), vec!["hoverProvider"]);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),
		Some(true)
	);

	assert_eq!(
		Strings(&Value, "/gap/declared"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"completionProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);
}

/// Checks that repeated runs produce identical values and output bytes.
#[test]
fn Deterministic_Output_Across_Runs() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Generated(&Dir);

	Write_Events(&Dir, &["completionProvider"]);

	let First =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("first run");

	let FirstText =
		std::fs::read_to_string(Dir.join("coverage.json")).expect("first file");

	let Second =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("second run");

	let SecondText = std::fs::read_to_string(Dir.join("coverage.json"))
		.expect("second file");

	assert_eq!(First, Second);

	assert_eq!(FirstText, SecondText);

	assert!(!FirstText.is_empty());
}

/// Checks that a missing `schema.json` falls back to parsing the Editor via
/// `Schema`.
#[test]
fn Parses_Editor_When_Schema_Json_Is_Absent() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	std::fs::create_dir_all(&Dir).expect("create water dir");

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	let Editor = Root.path().join("Editor");

	let Staging = Root.path().join("Staging");

	::Schema::Fixture::Fn(&Model(), &Staging).expect("generate TS fixtures");

	let FeaturesDir = Editor
		.join("src")
		.join("vs")
		.join("editor")
		.join("common")
		.join("services");

	let ExtHostDir = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common");

	std::fs::create_dir_all(&FeaturesDir).expect("create features dir");

	std::fs::create_dir_all(&ExtHostDir).expect("create extHost dir");

	std::fs::copy(
		Staging.join("languageFeatures.ts"),
		FeaturesDir.join("languageFeatures.ts"),
	)
	.expect("copy languageFeatures.ts");

	std::fs::copy(
		Staging.join("extHost.api.impl.ts"),
		ExtHostDir.join("extHost.api.impl.ts"),
	)
	.expect("copy extHost.api.impl.ts");

	let Value = Coverage::Fn(&Dir, &Editor).expect("coverage from Editor");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),
		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/schemaDeclared").and_then(|Item| Item.as_u64()),
		Some(4)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryDeclared")
			.and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Strings(&Value, "/declared"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"completionProvider",
			"hoverProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),
		Some(false)
	);
}

/// Checks refusals for a missing dictionary or map, malformed events and an
/// Editor without schema sources.
#[test]
fn Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	// Dictionary missing.
	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	Write_Dictionary(&Dir);

	// Map missing.
	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing map");

	assert!(Error.contains("Map_Missing"), "unexpected error: {Error}");

	Write_Map(&Dir);

	// Events malformed.
	std::fs::write(Dir.join("events.json"), "{ not json")
		.expect("write bad events");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("bad events");

	assert!(Error.contains("events.json"), "unexpected error: {Error}");

	std::fs::remove_file(Dir.join("events.json")).expect("remove bad events");

	// No schema.json and no Editor sources.
	let Bare = Root.path().join("Bare");

	std::fs::create_dir_all(&Bare).expect("create bare water dir");

	Write_Map(&Bare);

	let Error = Coverage::Fn(&Bare, &Root.path().join("Missing"))
		.expect_err("bad editor");

	assert!(
		Error.contains("schema sources not found"),
		"unexpected error: {Error}"
	);
}
