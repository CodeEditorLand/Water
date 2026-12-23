//! # Reverse::Test::Reverse: reverse pass contract
//!
//! ## Contract
//!
//! - Fixture-based tests over temporary Water directories: exact 1:1 observed
//!   `Port` normalization against the schema union dictionary (dictionary
//!   aliases of schema callable methods deduplicated and counted as `aliases`),
//!   the drained Harness events shape and the root `Events.json` shape,
//!   dictionary-only surfaces, unmatched gap rows, per-surface status,
//!   `Reverse.json` shape, deterministic output, Mountain-side stub validity,
//!   stale-artifact cleanup and naming-gate refusal.
//! - `MUST` fail when any count, list, ordering, artifact byte or status drifts
//!   between runs, or when an emitted identifier is absent from the schema
//!   (mechanism: `assert_eq!`/`assert!` panics).
//! - Proves the reverse artifact paths and counts match the generator-emitted
//!   `Emit/Summary.json` manifest instead of a hardcoded artifact list.
//!
//! ## Limits
//!
//! - Uses a synthetic five-surface schema model and temporary directories; the
//!   vendored Editor files are not read.
//! - `Reverse.json` counts and stub bytes are asserted against the fixture
//!   model; changing the fixture requires updating them.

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
use serde_json::{Value, json};
use tempfile::TempDir;
use Hosted::{Code, JSON};
use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};
use ::Schema::Schema::{Field, Interface, Method, Method_Param, Model};

/// Builds the fixture schema model used by every test.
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

		Methods:vec![
			Method {
				Name:"registerHoverProvider".into(),

				Namespace:"languages".into(),

				Params:vec![
					Method_Param {
						Name:"selector".into(),

						Type:"vscode.DocumentSelector".into(),

						Optional:false,

						Rest:false,
					},
					Method_Param {
						Name:"provider".into(),

						Type:"vscode.HoverProvider".into(),

						Optional:false,

						Rest:false,
					},
				],

				Return:"vscode.Disposable".into(),

				Signature:"registerHoverProvider(selector: \
				           vscode.DocumentSelector, provider: \
				           vscode.HoverProvider): vscode.Disposable"
					.into(),

				Target:vec!["registerHoverProvider".into()],
			},
			Method {
				Name:"registerDefinitionProvider".into(),

				Namespace:"languages".into(),

				Params:vec![
					Method_Param {
						Name:"selector".into(),

						Type:"vscode.DocumentSelector".into(),

						Optional:false,

						Rest:false,
					},
					Method_Param {
						Name:"provider".into(),

						Type:"vscode.DefinitionProvider".into(),

						Optional:false,

						Rest:false,
					},
				],

				Return:"vscode.Disposable".into(),

				Signature:"registerDefinitionProvider(selector: \
				           vscode.DocumentSelector, provider: \
				           vscode.DefinitionProvider): vscode.Disposable"
					.into(),

				Target:vec!["registerDefinitionProvider".into()],
			},
		],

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

/// Writes `Map/Mountain.json` with exact, fuzzy and none rows.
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
				"candidate": "VSCodeAPI/languages/registerDefinitionProvider",
				"match": "exact",
				"score": 1,
				"surface": "VSCodeAPI/languages/registerDefinitionProvider",
				"tile": "Mountain/VSCodeAPI/languages/registerDefinitionProvider"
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

/// One drained event row.
fn Row(Port:&str) -> Value {
	json!({
		"ArgsBytes": 0,
		"DurationMS": 0,
		"Error": false,
		"Flow": "flow",
		"PID": 1,
		"Port": Port,
		"ResultBytes": 0,
		"Stack": [Port]
	})
}

/// Writes `<Dir>/Events.json` as a plain event array.
fn Write_Events_Root(Dir:&Path, Ports:&[&str]) {
	let Items:Vec<Value> = Ports.iter().map(|Port| Row(Port)).collect();

	JSON::Write::Fn(&Dir.join("Events.json"), &json!(Items))
		.expect("write Events.json");
}

/// Writes `<Dir>/Harness/Events.json` in the drained shape
/// `{events, drained, targets}`.
fn Write_Events_Harness(Dir:&Path, Ports:&[&str]) {
	let Items:Vec<Value> = Ports.iter().map(|Port| Row(Port)).collect();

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

/// Reads a string array from a JSON pointer.
fn Strings(Value:&Value, Pointer:&str) -> Vec<String> {
	Value
		.pointer(Pointer)
		.and_then(|Item| Item.as_array())
		.expect("array pointer")
		.iter()
		.map(|Item| Item.as_str().expect("string item").to_string())
		.collect()
}

/// Reads a numeric count from `/counts/<Name>`.
fn Count(Value:&Value, Name:&str) -> Option<u64> {
	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}

/// Reads the generator-emitted Water summary manifest.
fn Summary() -> Value {
	serde_json::from_str(include_str!("../../Emit/Summary.json"))
		.expect("Emit/Summary.json parses")
}

/// Sorted reverse-pass artifact paths from the emitted summary.
fn Expected_Artifacts(Summary:&Value) -> Vec<String> {
	Strings(Summary, "/reverse/artifacts")
}

/// Surface stub names derived from the expected artifact paths.
fn Expected_Surfaces(Artifacts:&[String]) -> Vec<String> {
	Artifacts
		.iter()
		.filter_map(|Path| Path.strip_prefix("Reverse/Mountain/Generated/"))
		.filter_map(|Name| Name.strip_suffix(".rs"))
		.filter(|Name| *Name != "Module" && *Name != "Matrix")
		.map(|Name| Name.to_string())
		.collect()
}

/// Sorted snapshot of every file under `<Dir>/Reverse` (relative path, bytes).
fn Snapshot(Dir:&Path) -> Vec<(String, String)> {
	/// Walks `Dir` recursively, pushing `(relative path, text)` pairs.
	fn Visit(Base:&Path, Dir:&Path, Out:&mut Vec<(String, String)>) {
		let mut Entries:Vec<_> = std::fs::read_dir(Dir)
			.expect("read generated dir")
			.flatten()
			.map(|Entry| Entry.path())
			.collect();

		Entries.sort();

		for Path in Entries {
			if Path.is_dir() {
				Visit(Base, &Path, Out);
			} else {
				Out.push((
					Path.strip_prefix(Base)
						.expect("strip base")
						.to_string_lossy()
						.to_string(),
					std::fs::read_to_string(&Path).expect("read artifact"),
				));
			}
		}
	}

	let Root = Dir.join("Reverse");

	let mut Out:Vec<(String, String)> = Vec::new();

	Visit(&Root, &Root, &mut Out);

	Out
}

/// Asserts counts, surface lists, the exact top-level keys, the written file
/// and the sorted artifact list for one reverse run.
#[test]
fn Normalizes_Observed_And_Writes_Reverse_JSON() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Root(
		&Dir,
		&["VSCodeAPI/languages/registerHoverProvider", "completionProvider"],
	);

	let Value = Reverse::Fn(&Dir).expect("reverse");

	assert_eq!(Count(&Value, "aliases"), Some(0));

	assert_eq!(Count(&Value, "declared"), Some(7));

	assert_eq!(Count(&Value, "observed"), Some(2));

	assert_eq!(Count(&Value, "schema_observed"), Some(2));

	assert_eq!(Count(&Value, "dictionary_observed"), Some(0));

	assert_eq!(Count(&Value, "emitted"), Some(2));

	assert_eq!(Count(&Value, "declared_only"), Some(2));

	assert_eq!(Count(&Value, "dictionary_only"), Some(2));

	assert_eq!(Count(&Value, "unmatched"), Some(0));

	let Summary = Summary();

	let Expected_Artifacts = Expected_Artifacts(&Summary);

	let Expected_Surfaces = Expected_Surfaces(&Expected_Artifacts);

	assert_eq!(
		Count(&Value, "artifacts"),
		Some(Expected_Artifacts.len() as u64)
	);

	assert_eq!(
		Count(&Value, "artifacts"),
		Summary["reverse"]["counts"]["artifacts"].as_u64()
	);

	assert!(Strings(&Value, "/aliases").is_empty());

	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["completionProvider", "registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/declared_only"),
		vec!["hoverProvider", "setNotebookTypeResolver"]
	);

	assert_eq!(
		Strings(&Value, "/dictionary_only"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert!(Strings(&Value, "/unmatched").is_empty());

	// Exact rows only; fuzzy/none rows are gap rows and are not emitted.
	assert!(
		!Strings(&Value, "/observed")
			.iter()
			.any(|Name| Name.contains("CompletionItem"))
	);

	// Top-level shape is exactly the seven documented keys.
	let Object = Value.as_object().expect("object");

	let Keys:BBTreeSet<&str> = Object.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"counts",
			"aliases",
			"observed",
			"unmatched",
			"declared_only",
			"dictionary_only",
			"artifacts"
		])
	);

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Reverse.json")).expect("Reverse.json parses"),
		Value
	);

	// Every declared surface plus Module.rs and Matrix.rs is on disk.
	for Surface in &Expected_Surfaces {
		assert!(
			Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Surface}.rs"))
				.is_file(),
			"missing stub for {Surface}"
		);
	}

	assert!(Dir.join("Reverse/Mountain/Generated/Module.rs").is_file());

	assert!(Dir.join("Reverse/Mountain/Generated/Matrix.rs").is_file());

	let Artifacts = Strings(&Value, "/artifacts");

	assert_eq!(Artifacts, Expected_Artifacts);

	let mut Sorted = Artifacts.clone();

	Sorted.sort();

	assert_eq!(Artifacts, Sorted);
}

/// Asserts drained-shape events normalize, unmatched gap rows stay verbatim
/// and sorted, unmatched ports never become artifacts, and per-surface
/// `STATUS` is `observed`, `emitted` or `declared_only`.
#[test]
fn Harness_Events_Shape_And_Unmatched_Gap_Rows() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Harness(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"completionProvider",
			"VSCodeAPI/languages/registerTotallyUnknownProvider",
			"hoverProviderExtra",
			"notASurface",
		],
	);

	let Value = Reverse::Fn(&Dir).expect("reverse");

	assert_eq!(Count(&Value, "observed"), Some(2));

	assert_eq!(Count(&Value, "unmatched"), Some(3));

	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["completionProvider", "registerHoverProvider"]
	);

	// Exact matching only: unknown names and non-symbols are gap rows kept
	// verbatim and sorted.
	assert_eq!(
		Strings(&Value, "/unmatched"),
		vec![
			"VSCodeAPI/languages/registerTotallyUnknownProvider",
			"hoverProviderExtra",
			"notASurface"
		]
	);

	// Unmatched ports never become artifacts.
	for Name in Strings(&Value, "/unmatched") {
		assert!(
			!Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Name}.rs"))
				.is_file(),
			"unmatched port emitted an artifact: {Name}"
		);
	}

	// Per-surface status: observed wins over emitted, emitted is map-only,
	// declared_only is neither.
	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/registerHoverProvider.rs")
			)
			.expect("hover stub"),
			"STATUS"
		)
		.as_deref(),
		Some("observed")
	);

	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(Dir.join(
				"Reverse/Mountain/Generated/registerDefinitionProvider.rs"
			))
			.expect("definition stub"),
			"STATUS"
		)
		.as_deref(),
		Some("emitted")
	);

	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/hoverProvider.rs")
			)
			.expect("field stub"),
			"STATUS"
		)
		.as_deref(),
		Some("declared_only")
	);
}

/// Asserts dictionary-only surfaces normalize and are counted but emit no
/// stub.
#[test]
fn Dictionary_Surfaces_Normalize_Without_Artifacts() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Harness(
		&Dir,
		&[
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"VSCodeAPI/languages/registerHoverProvider",
			"Node/fs/readFileSync",
		],
	);

	let Value = Reverse::Fn(&Dir).expect("reverse");

	assert_eq!(Count(&Value, "declared"), Some(7));

	assert_eq!(Count(&Value, "observed"), Some(3));

	assert_eq!(Count(&Value, "schema_observed"), Some(1));

	assert_eq!(Count(&Value, "dictionary_observed"), Some(2));

	assert_eq!(Count(&Value, "dictionary_only"), Some(2));

	assert_eq!(Count(&Value, "unmatched"), Some(1));

	assert_eq!(
		Strings(&Value, "/observed"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"registerHoverProvider"
		]
	);

	assert_eq!(Strings(&Value, "/unmatched"), vec!["Node/fs/readFileSync"]);

	// Dictionary-only surfaces normalize but never become stubs.
	for Name in
		["VSCodeAPI/tasks/fetchTasks", "VSCodeAPI/tasks/registerTaskProvider"]
	{
		assert!(
			!Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Name}.rs"))
				.is_file(),
			"dictionary-only surface emitted an artifact: {Name}"
		);
	}
}

/// Asserts schema symbols win over dictionary surfaces and full-path aliases
/// are reported separately.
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
				"VSCodeAPI/tasks/fetchTasks",
				"fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	Write_Map(&Dir);

	Write_Events_Harness(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/fetchTasksExtra",
		],
	);

	let Value = Reverse::Fn(&Dir).expect("reverse");

	// The dictionary's `VSCodeAPI/languages/registerHoverProvider` aliases the
	// schema callable method registerHoverProvider and is excluded from
	// declared (schema 5 + dictionary distinct 2 = 7), reported as an alias.
	assert_eq!(Count(&Value, "aliases"), Some(1));

	assert_eq!(Count(&Value, "declared"), Some(7));

	assert_eq!(Count(&Value, "observed"), Some(2));

	assert_eq!(Count(&Value, "schema_observed"), Some(1));

	assert_eq!(Count(&Value, "dictionary_observed"), Some(1));

	assert_eq!(Count(&Value, "unmatched"), Some(1));

	assert_eq!(
		Strings(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/observed"),
		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/unmatched"),
		vec!["VSCodeAPI/tasks/fetchTasksExtra"]
	);

	// The schema artifact reflects the schema-scoped observed status even
	// though the full path is also a dictionary surface.
	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/registerHoverProvider.rs")
			)
			.expect("hover stub"),
			"STATUS"
		)
		.as_deref(),
		Some("observed")
	);

	let Schema = Declared::Fn(&Model());

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Preferred::Fn(
			"VSCodeAPI/languages/registerHoverProvider",
			&Schema,
			&Dictionary
		),
		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Preferred::Fn("VSCodeAPI/tasks/fetchTasks", &Schema, &Dictionary),
		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Preferred::Fn("Other/fetchTasks", &Schema, &Dictionary),
		Some("fetchTasks".to_string())
	);
}

/// Asserts callable-method aliases are excluded from the union while
/// field-named dictionary paths stay distinct.
#[test]
fn Dictionary_Aliases_Are_Deduplicated_From_Declared() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				// Alias of schema callable method registerHoverProvider.
				"VSCodeAPI/languages/registerHoverProvider",
				// Final segment names an interface field, not a callable
				// method: a distinct dictionary surface, not an alias.
				"VSCodeAPI/languages/hoverProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	Write_Map(&Dir);

	Write_Events_Root(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	let Value = Reverse::Fn(&Dir).expect("reverse");

	// Schema declared (5 incl. fields) + distinct dictionary surfaces (2:
	// hoverProvider path, fetchTasks) = 7; the alias is reported separately.
	assert_eq!(Count(&Value, "aliases"), Some(1));

	assert_eq!(Count(&Value, "declared"), Some(7));

	assert_eq!(Count(&Value, "dictionary_only"), Some(2));

	assert_eq!(Count(&Value, "dictionary_observed"), Some(0));

	assert_eq!(Count(&Value, "schema_observed"), Some(1));

	assert_eq!(Count(&Value, "observed"), Some(1));

	assert_eq!(
		Strings(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/dictionary_only"),
		vec!["VSCodeAPI/languages/hoverProvider", "VSCodeAPI/tasks/fetchTasks"]
	);

	assert_eq!(Strings(&Value, "/observed"), vec!["registerHoverProvider"]);

	let Schema = Declared::Fn(&Model());

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
		"VSCodeAPI/languages/hoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	assert_eq!(
		Aliases::Fn(&Model(), &Dictionary),
		BBTreeSet::from([
			"VSCodeAPI/languages/registerHoverProvider".to_string()
		])
	);

	let Union = Union::Fn(&Model(), &Dictionary);

	assert_eq!(Union.len(), 7);

	assert!(!Union.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert!(Union.contains("VSCodeAPI/languages/hoverProvider"));

	assert_eq!(Schema.len(), 5);
}

/// Asserts `Harness/Events.json` wins over the root `Events.json`.
#[test]
fn Prefers_Harness_Events_Over_Root_Events() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Harness(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	Write_Events_Root(&Dir, &["completionProvider"]);

	assert_eq!(
		Strings(&Reverse::Fn(&Dir).expect("reverse"), "/observed"),
		vec!["registerHoverProvider"]
	);
}

/// Asserts repeated runs produce identical JSON, bytes and artifact snapshots.
#[test]
fn Deterministic_Output_Across_Runs() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Harness(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"completionProvider",
			"VSCodeAPI/languages/registerTotallyUnknownProvider",
		],
	);

	let First = Reverse::Fn(&Dir).expect("first run");

	let FirstText =
		std::fs::read_to_string(Dir.join("Reverse.json")).expect("first file");

	let FirstSnapshot = Snapshot(&Dir);

	assert_eq!(First, Reverse::Fn(&Dir).expect("second run"));

	assert_eq!(
		FirstText,
		std::fs::read_to_string(Dir.join("Reverse.json")).expect("second file")
	);

	assert_eq!(FirstSnapshot, Snapshot(&Dir));

	assert!(!FirstText.is_empty());

	assert!(!FirstSnapshot.is_empty());
}

/// Asserts a pre-existing stub in `Generated` is removed by the run.
#[test]
fn Clears_Stale_Artifacts() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Root(&Dir, &["hoverProvider"]);

	let Stale = Dir
		.join("Reverse")
		.join("Mountain")
		.join("Generated")
		.join("RemovedSurface.rs");

	std::fs::create_dir_all(Stale.parent().expect("generated parent"))
		.expect("create generated dir");

	std::fs::write(&Stale, "// stale\n").expect("write stale stub");

	let _ = Reverse::Fn(&Dir).expect("reverse");

	assert!(!Stale.exists(), "stale stub survived the run");
}

/// Asserts gate acceptance and refusal messages and exact normalization
/// without case folding or token overlap.
#[test]
fn Naming_Gate_Refuses_Unknown_Identifier() {
	let Model = Model();

	let Symbols = Symbols::Fn(&Model);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/tasks/fetchTasks".to_string(),
		"fetchTasks".to_string(),
	]);

	let mut Surfaces:BBTreeSet<String> = BBTreeSet::new();

	Surfaces.insert("hoverProvider".into());

	Surfaces.insert("registerHoverProvider".into());

	Gate::Fn(&Surfaces, &Model, &Dictionary)
		.expect("schema identifiers pass the gate");

	// The naming gate accepts dictionary surfaces as known names too.
	let Mut_Dictionary:BBTreeSet<String> =
		BBTreeSet::from(["fetchTasks".to_string()]);

	Gate::Fn(&Mut_Dictionary, &Model, &Dictionary)
		.expect("dictionary identifiers pass the gate");

	// A dictionary path is known but not a valid Rust identifier.
	let Path_Surface:BBTreeSet<String> =
		BBTreeSet::from(["VSCodeAPI/tasks/fetchTasks".to_string()]);

	let Error = Gate::Fn(&Path_Surface, &Model, &Dictionary)
		.expect_err("path is not a Rust identifier");

	assert!(
		Error.contains("not a valid Rust identifier"),
		"unexpected error: {Error}"
	);

	assert!(
		!Error.contains("not a declared surface"),
		"unexpected error: {Error}"
	);

	// Normalization is exact: no case folding, no token overlap.
	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerHoverProvider", &Symbols),
		Some("registerHoverProvider".to_string())
	);

	let Union = Union::Fn(&Model, &Dictionary);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/tasks/fetchTasks", &Union),
		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerHoverProvider", &Union),
		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Normalize::Fn("hoverProvider", &Symbols),
		Some("hoverProvider".into())
	);

	assert_eq!(
		Normalize::Fn(
			"VSCodeAPI/languages/registerHoverProviderExtra",
			&Symbols
		),
		None
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/languages/registerhoverprovider", &Symbols),
		None
	);

	assert_eq!(
		Normalize::Fn("VSCodeAPI/window/registerHoverProvider", &Symbols),
		Some("registerHoverProvider".to_string())
	);

	Surfaces.insert("notInSchema".into());

	let Error =
		Gate::Fn(&Surfaces, &Model, &Dictionary).expect_err("gate must refuse");

	assert!(Error.contains("Naming gate refused"), "unexpected error: {Error}");

	assert!(Error.contains("notInSchema"), "unexpected error: {Error}");

	// An unknown identifier that is not a valid Rust identifier is refused too.
	let mut Invalid:BBTreeSet<String> = BBTreeSet::new();

	Invalid.insert("hover-provider".into());

	let Error = Gate::Fn(&Invalid, &Model, &Dictionary)
		.expect_err("invalid ident refused");

	assert!(Error.contains("Naming gate refused"), "unexpected error: {Error}");
}

/// Asserts each stub parses as Rust, is keyed by the exact surface name, and
/// agrees with `Module.rs` and `Matrix.rs`.
#[test]
fn Artifacts_Are_Valid_Rust_Keyed_By_Surface() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Map(&Dir);

	Write_Events_Root(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	let _ = Reverse::Fn(&Dir).expect("reverse");

	let Generated = Dir.join("Reverse").join("Mountain").join("Generated");

	let Summary = Summary();

	let Expected_Artifacts = Expected_Artifacts(&Summary);

	let Surfaces = Expected_Surfaces(&Expected_Artifacts);

	for Surface in &Surfaces {
		let Text =
			std::fs::read_to_string(Generated.join(format!("{Surface}.rs")))
				.expect("read stub");

		assert_eq!(
			Code::Const::Fn(&Text, "SURFACE").as_deref(),
			Some(Surface.as_str()),
			"SURFACE const drifted for {Surface}"
		);

		let File = syn::parse_file(&Text).expect("stub parses as Rust");

		assert_eq!(
			File.items
				.iter()
				.find_map(|Item| {
					match Item {
						syn::Item::Trait(Trait) => {
							Some(Trait.ident.to_string())
						},

						_ => None,
					}
				})
				.as_deref(),
			Some(Surface.as_str()),
			"trait not keyed by exact surface name for {Surface}"
		);

		assert_eq!(
			File.items
				.iter()
				.find_map(|Item| {
					match Item {
						syn::Item::Impl(Impl) => {
							Impl.trait_.as_ref().map(|(Path, _)| {
								Path.segments
									.last()
									.expect("segment")
									.ident
									.to_string()
							})
						},

						_ => None,
					}
				})
				.as_deref(),
			Some(Surface.as_str()),
			"impl not keyed by exact surface name for {Surface}"
		);
	}

	let Module_Text = std::fs::read_to_string(Generated.join("Module.rs"))
		.expect("Module.rs");

	let Module_File =
		syn::parse_file(&Module_Text).expect("Module.rs parses as Rust");

	let Modules:BBTreeSet<String> = Module_File
		.items
		.iter()
		.filter_map(|Item| {
			match Item {
				syn::Item::Mod(Module) => Some(Module.ident.to_string()),

				_ => None,
			}
		})
		.collect();

	assert_eq!(
		Modules,
		Surfaces
			.iter()
			.map(|Name| Name.to_string())
			.collect::<BBTreeSet<String>>()
	);

	for Surface in &Surfaces {
		assert!(
			Module_Text.contains(&format!("#[path = \"{Surface}.rs\"]")),
			"Module.rs missing #[path] for {Surface}"
		);
	}

	let Matrix_Text = std::fs::read_to_string(Generated.join("Matrix.rs"))
		.expect("Matrix.rs");

	syn::parse_file(&Matrix_Text).expect("Matrix.rs parses as Rust");

	for Surface in &Surfaces {
		assert!(
			Matrix_Text.contains(Surface.as_str()),
			"Matrix.rs missing {Surface}"
		);
	}
}

/// Asserts every missing or malformed input and every bad `Port` returns the
/// documented `Err`.
#[test]
fn Refuses_Missing_Inputs_And_Malformed_JSON() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	// Dictionary missing.
	let Error = Reverse::Fn(&Dir).expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	Write_Dictionary(&Dir);

	// Map missing.
	let Error = Reverse::Fn(&Dir).expect_err("missing map");

	assert!(Error.contains("Map_Missing"), "unexpected error: {Error}");

	Write_Map(&Dir);

	// Events missing (neither Harness/Events.json nor Events.json).
	let Error = Reverse::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "unexpected error: {Error}");

	// Events malformed.
	std::fs::write(Dir.join("Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Reverse::Fn(&Dir).expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	std::fs::remove_file(Dir.join("Events.json")).expect("remove bad events");

	// Event row without a string Port.
	Write_Events_Root(&Dir, &["hoverProvider"]);

	JSON::Write::Fn(&Dir.join("Events.json"), &json!([{ "Flow": "flow" }]))
		.expect("write portless event");

	let Error = Reverse::Fn(&Dir).expect_err("portless event");

	assert!(
		Error.contains("missing string `Port`"),
		"unexpected error: {Error}"
	);

	// Empty Port.
	Write_Events_Root(&Dir, &[""]);

	let Error = Reverse::Fn(&Dir).expect_err("empty port");

	assert!(Error.contains("empty `Port`"), "unexpected error: {Error}");

	// Missing Schema.json.
	let Bare = Root.path().join("Bare");

	std::fs::create_dir_all(&Bare).expect("create bare dir");

	Write_Map(&Bare);

	Write_Events_Root(&Bare, &["hoverProvider"]);

	let Error = Reverse::Fn(&Bare).expect_err("missing schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");

	// Malformed Schema.json.
	std::fs::write(Bare.join("Schema.json"), "{ not json")
		.expect("write bad schema");

	let Error = Reverse::Fn(&Bare).expect_err("bad schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");
}
