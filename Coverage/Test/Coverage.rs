//! # Coverage::Test::Coverage: coverage ledger contract
//!
//! ## Contract
//!
//! - Fixture-based tests over temporary Water directories: declared schema
//!   fields/methods union dictionary surfaces, emitted map rows and generated
//!   artifacts, observed normalized events (`Harness`/root) or tile receipts,
//!   sorted gap lists, deterministic output, Editor parsing through `Schema`
//!   when `Schema.json` is absent, optional `Unobservable.json` classification
//!   rows (`{Surface, Witness}`) moving surfaces out of `route/gap`, and the
//!   `Policy.json` coverage gate (`route/policyMissing` fails `Check` when
//!   incomplete and passes when complete).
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

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::json;
use tempfile::TempDir;
use ::Coverage::Coverage;
use Hosted::JSON;
use ::Schema::Schema::{Field, Interface, Method, Method_Param, Model};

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

				Params:vec![Method_Param {
					Name:"resolver".into(),

					Type:"NotebookInfoResolver | undefined".into(),

					Optional:false,

					Rest:false,
				}],

				Return:"void".into(),

				Signature:"setNotebookTypeResolver(resolver: \
				           NotebookInfoResolver | undefined): void"
					.into(),

				Target:Vec::new(),
			}],
		}],

		Methods:vec![Method {
			Name:"registerHoverProvider".into(),

			Namespace:"languages".into(),

			Params:vec![
				Method_Param {
					Name:"selector".into(),

					Type:"DocumentSelector".into(),

					Optional:false,

					Rest:false,
				},
				Method_Param {
					Name:"provider".into(),

					Type:"HoverProvider".into(),

					Optional:false,

					Rest:false,
				},
			],

			Return:"Disposable".into(),

			Signature:"registerHoverProvider(selector: DocumentSelector, \
			           provider: HoverProvider): Disposable"
				.into(),

			Target:vec!["registerHoverProvider".into()],
		}],

		API:Vec::new(),

		Types:Default::default(),
	}
}

/// Writes a typed `Schema.json` into `Dir`.
fn Write_Schema(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write::Fn(&Dir.join("Schema.json"), &Model())
		.expect("write Schema.json");
}

/// Writes `<Dir>/Dictionary.json` with exact surfaces (one duplicate to prove
/// deduplication).
fn Write_Dictionary(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");
}

/// Writes a `Map/Mountain.json` with exact, fuzzy and none rows.
fn Write_Map(Dir:&Path) {
	let Map = json!({
		"files": [
			{
				"candidate": "registerHoverProvider",
				"match": "exact",
				"score": 1,
				"surface": "registerHoverProvider",
				"tile": "Mountain/registerHoverProvider"
			},
			{
				"candidate": "VSCodeAPI/languages/registerCompletionItemProvider",
				"match": "fuzzy",
				"score": 2,
				"surface": "VSCodeAPI/languages/registerCompletionItemProvider",
				"tile": "Mountain/VSCodeAPI/languages/registerCompletionItemProvider"
			},
			{
				"candidate": "",
				"match": "none",
				"score": 0,
				"surface": "",
				"tile": ""
			}
		],
		"route": "Mountain"
	});

	let Path = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(Path.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&Path, &Map).expect("write Mountain map");
}

/// Writes the generated Water artifact whose keys are schema fields.
fn Write_Generated(Dir:&Path) {
	let Path = Dir
		.join("Generated")
		.join("Water")
		.join("ILanguageFeaturesService.json");

	std::fs::create_dir_all(Path.parent().expect("generated parent"))
		.expect("create generated dir");

	JSON::Write::Fn(
		&Path,
		&json!({
			"hoverProvider": "VSCodeAPI/languages/registerHoverProvider"
		}),
	)
	.expect("write generated artifact");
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

	JSON::Write::Fn(&Dir.join("Events.json"), &json!(Items))
		.expect("write Events.json");
}

/// Writes `<Dir>/Harness/Events.json` in the drained shape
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

	let Path = Dir.join("Harness").join("Events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&Path,

		&json!({
			"drained": [{ "events": Items.clone(), "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness Events.json");
}

/// Writes `<Dir>/Unobservable.json` rows `{Surface, Witness}`.
fn Write_Unobservable(Dir:&Path, Rows:&[(&str, &str)]) {
	let Items:Vec<serde_json::Value> = Rows
		.iter()
		.map(|(Surface, Witness)| {
			json!({
				"Surface": Surface,
				"Witness": Witness
			})
		})
		.collect();

	JSON::Write::Fn(&Dir.join("Unobservable.json"), &json!(Items))
		.expect("write Unobservable.json");
}

/// Writes `<Dir>/Policy.json` rows with `Surface` names.
fn Write_Policy(Dir:&Path, Surfaces:&[&str]) {
	let Rows:Vec<serde_json::Value> = Surfaces
		.iter()
		.map(|Surface| {
			json!({
				"Effect": "Read",
				"Skip": false,
				"Strategy": "Fuzz",
				"Surface": Surface
			})
		})
		.collect();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": Rows }))
		.expect("write Policy.json");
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

/// Checks counts, gap lists, sorted output and the written `Coverage.json`.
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

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Coverage.json"))
			.expect("Coverage.json parses"),
		Value
	);
}

/// Checks that `Harness/Events.json` wins over root `Events.json` and that
/// unmatched ports are kept.
#[test]
fn Harness_Drained_Events_Preferred_And_Normalized() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	let Map = json!({ "files": [], "route": "Mountain" });

	let MapPath = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(MapPath.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&MapPath, &Map).expect("write map");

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

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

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

	let Schema:BBTreeSet<String> =
		BBTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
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

/// Checks observation from `Tile/**/*.json` when no events file exists.
#[test]
fn Observed_From_Tile_Receipts_When_No_Events() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	let Map = json!({ "files": [], "route": "Mountain" });

	let MapPath = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(MapPath.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&MapPath, &Map).expect("write map");

	let TilePath = Dir.join("Tile").join("R3").join("hover.json");

	std::fs::create_dir_all(TilePath.parent().expect("tile parent"))
		.expect("create Tile dir");

	JSON::Write::Fn(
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
		std::fs::read_to_string(Dir.join("Coverage.json")).expect("first file");

	assert_eq!(
		First,
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("second run")
	);

	assert_eq!(
		FirstText,
		std::fs::read_to_string(Dir.join("Coverage.json"))
			.expect("second file")
	);

	assert!(!FirstText.is_empty());
}

/// Checks that a missing `Schema.json` falls back to parsing the Editor via
/// `Schema`.
#[test]
fn Parses_Editor_When_Schema_JSON_Is_Absent() {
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
	std::fs::write(Dir.join("Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	std::fs::remove_file(Dir.join("Events.json")).expect("remove bad events");

	// No Schema.json and no Editor sources.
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

/// Checks that `Unobservable.json` rows join `route/unobservable`, stay out
/// of `route/gap`, and stay sorted and deterministic.
#[test]
fn Unobservable_Rows_Classify_And_Leave_Route_Gap() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/extraTask"
			]
		}),
	)
	.expect("write Dictionary.json");

	Write_Map(&Dir);

	Write_Events(
		&Dir,
		&["completionProvider", "VSCodeAPI/languages/registerHoverProvider"],
	);

	Write_Unobservable(
		&Dir,
		&[
			("VSCodeAPI/tasks/registerTaskProvider", "witness b"),
			("VSCodeAPI/tasks/fetchTasks", "witness a"),
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/unobservable").and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Value
			.pointer("/route/counts/unobservable")
			.and_then(|Item| Item.as_u64()),
		Some(2)
	);

	assert_eq!(
		Strings(&Value, "/unobservable"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		Strings(&Value, "/route/unobservable"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		Strings(&Value, "/route/gap"),
		vec!["VSCodeAPI/tasks/extraTask"]
	);

	assert!(Sorted(&Strings(&Value, "/route/unobservable")));

	assert!(Sorted(&Strings(&Value, "/route/gap")));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Coverage.json"))
			.expect("Coverage.json parses"),
		Value
	);
}

/// Checks refusals for malformed `Unobservable.json` shapes and rows.
#[test]
fn Refuses_Malformed_Unobservable_Rows() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	// Malformed JSON.
	std::fs::write(Dir.join("Unobservable.json"), "{ not json")
		.expect("write malformed Unobservable.json");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("malformed unobservable JSON");

	assert!(Error.contains("Unobservable.json"), "unexpected error: {Error}");

	// Non-array top-level shape.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!({
			"Surface": "VSCodeAPI/tasks/fetchTasks",
			"Witness": "witness"
		}),
	)
	.expect("write non-array Unobservable.json");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-array unobservable");

	assert!(
		Error.contains("expected an array of unobservable rows"),
		"unexpected error: {Error}"
	);

	// Row missing Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Witness": "witness" }]),
	)
	.expect("write missing Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");

	// Row with non-string Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": 1, "Witness": "witness" }]),
	)
	.expect("write non-string Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-string unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");

	// Row with empty Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": "   ", "Witness": "witness" }]),
	)
	.expect("write empty Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("empty unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");
}

/// Checks refusals for missing, non-string or empty `Witness` rows.
#[test]
fn Refuses_Empty_Unobservable_Witness() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	// Row missing Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks" }]),
	)
	.expect("write missing Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with empty Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": "" }]),
	)
	.expect("write empty Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("empty unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with whitespace-only Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": "   " }]),
	)
	.expect("write whitespace Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("whitespace unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with non-string Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),
		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": 1 }]),
	)
	.expect("write non-string Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-string unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");
}

/// Writes the minimal Water fixture whose route partition is closed: every
/// route-declared surface is observed, with zero gap and zero unmatched.
fn Write_Closed_Route(Dir:&Path) {
	Write_Schema(Dir);

	Write_Dictionary(Dir);

	Write_Map(Dir);

	Write_Events(
		Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);
}

/// Checks that a route-declared surface without a Policy row is reported in
/// `route/policyMissing` and fails `Coverage::Check` with a sample.
#[test]
fn Policy_Missing_Fails_Route_Check() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Closed_Route(&Dir);

	Write_Policy(
		&Dir,
		&["VSCodeAPI/tasks/fetchTasks", "VSCodeAPI/tasks/registerTaskProvider"],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value
			.pointer("/route/counts/policyMissing")
			.and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Strings(&Value, "/route/policyMissing"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	let Error = Coverage::Check(&Dir).expect_err("policy missing gate");

	assert!(Error.contains("policyMissing 1"), "unexpected error: {Error}");

	assert!(
		Error.contains("VSCodeAPI/languages/registerHoverProvider"),
		"unexpected error: {Error}"
	);
}

/// Checks that Policy rows for every route-declared surface yield
/// `policyMissing == 0` and pass `Coverage::Check`.
#[test]
fn Policy_Complete_Passes_Route_Check() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Closed_Route(&Dir);

	Write_Policy(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value
			.pointer("/route/counts/policyMissing")
			.and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert!(Strings(&Value, "/route/policyMissing").is_empty());

	let Detail = Coverage::Check(&Dir).expect("policy complete gate");

	assert!(
		Detail.contains("gap 0 policyMissing 0 unmatched 0"),
		"unexpected detail: {Detail}"
	);
}

/// Checks that `CDP/switch` is classified as a control surface: it is reported
/// under `control`, never enters `unmatched` or the route gap, and `Check`
/// still passes with a closed route partition.
#[test]
fn Control_Port_Is_Partitioned_Out_Of_Gap() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Closed_Route(&Dir);

	Write_Policy(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	Write_Events(
		&Dir,
		&[
			"CDP/switch",
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(Strings(&Value, "/route/control"), vec!["CDP/switch"]);

	assert_eq!(
		Value.pointer("/route/counts/control").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert_eq!(
		Value.pointer("/route/counts/gap").and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/route/counts/unmatched").and_then(|Item| Item.as_u64()),
		Some(0)
	);

	assert!(Strings(&Value, "/route/gap").is_empty());

	assert!(Strings(&Value, "/unmatched").is_empty());

	assert!(
		Strings(&Value, "/observed")
			.iter()
			.all(|Item| Item.as_str() != "CDP/switch")
	);

	let Detail = Coverage::Check(&Dir).expect("control partition gate");

	assert!(
		Detail.contains("control 1") && Detail.contains("gap 0"),
		"unexpected detail: {Detail}"
	);
}
