//! # Parity::Test::Parity: replay parity and receipts contract
//!
//! ## Contract
//!
//! - Fixture helpers (`Model`, `Write_Schema`, `Write_Dictionary`,
//!   `Write_Stubs`, `Write_Events_Harness`, `Write_Optional`, `Fixture`) build
//!   temporary Water directories.
//! - `Classifies_Match_Mismatch_And_Unexercised`,
//!   `Interface_Fields_Are_Not_Declared_Surfaces`,
//!   `Dictionary_Aliases_Are_Excluded_From_Declared` and
//!   `Expected_Failures_Are_Classified_Separately` prove declared/alias/field
//!   counts and `match`/`expected`/`mismatch`/`unexercised` classification.
//! - `Deterministic_Output_Across_Runs`, `Receipts_*` and
//!   `Prefers_Harness_Events_And_Falls_Back_To_Root_Events` prove deterministic
//!   `parity.json` and receipts, present-file digests and events fallback.
//! - `Refuses_Missing_Inputs_And_Invalid_Artifacts` proves missing schema,
//!   dictionary, events or reverse artifacts and malformed inputs/stubs return
//!   `Err`.
//! - `MUST` fail the test when any count, list, ordering, digest or refusal
//!   drifts.
//!
//! ## Limits
//!
//! - Fixtures use synthetic schema, dictionary and reverse stubs, not a real
//!   Editor or generated Reverse tree.
//! - Only the `parity.json` and `receipts/Parity.json` surfaces are asserted.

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

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Parity::{JSON, Parity};
use ::Schema::Schema::{Field, Interface, Method, Model};

/// Exact schema-declared surface names used by the fixture model.
const SCHEMA_NAMES:[&str; 4] = [
	"hoverProvider",
	"completionProvider",
	"setNotebookTypeResolver",
	"registerHoverProvider",
];

/// Builds the fixture schema model with interface fields, one interface method
/// and one namespace method.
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
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write dictionary.json");
}

/// Writes one Reverse stub per schema-declared surface plus the module
/// and matrix index files.
fn Write_Stubs(Dir:&Path) {
	let Out = Dir.join("Reverse").join("Mountain").join("Generated");

	std::fs::create_dir_all(&Out).expect("create generated dir");

	for Name in SCHEMA_NAMES {
		std::fs::write(
			Out.join(format!("{Name}.rs")),
			format!("pub const SURFACE: &str = \"{Name}\";\n"),
		)
		.expect("write stub");
	}

	std::fs::write(Out.join("Module.rs"), "pub struct Surface;\n")
		.expect("write Module.rs");

	std::fs::write(
		Out.join("Matrix.rs"),
		"pub const MATRIX: &[(&str, &str)] = &[];\n",
	)
	.expect("write Matrix.rs");
}

/// One recorded event row with the default `flow` Flow.
fn Event(Port:&str, ArgsBytes:u64, ResultBytes:u64, Error:bool) -> Value {
	Event_Flow(Port, ArgsBytes, ResultBytes, Error, "flow")
}

/// One recorded event row with an explicit `Flow`.
fn Event_Flow(
	Port:&str,

	ArgsBytes:u64,

	ResultBytes:u64,

	Error:bool,

	Flow:&str,
) -> Value {
	json!({
		"ArgsBytes": ArgsBytes,
		"DurationMS": 0,
		"Error": Error,
		"Flow": Flow,
		"PID": 1,
		"Port": Port,
		"ResultBytes": ResultBytes,
		"Stack": [Port]
	})
}

/// Writes `<Dir>/Harness/events.json` in the drained shape
/// `{events, drained, targets}`.
fn Write_Events_Harness(Dir:&Path, Items:&[Value]) {
	let Path = Dir.join("Harness").join("events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write(
		&Path,
		&json!({
			"drained": [{ "events": Items, "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness events.json");
}

/// Writes the optional map, reverse and coverage files.
fn Write_Optional(Dir:&Path) {
	let Map = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(Map.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write(&Map, &json!({ "files": [], "route": "Mountain" }))
		.expect("write map");

	JSON::Write(&Dir.join("reverse.json"), &json!({ "counts": {} }))
		.expect("write reverse.json");

	JSON::Write(&Dir.join("coverage.json"), &json!({ "counts": {} }))
		.expect("write coverage.json");
}

/// Base fixture: schema, dictionary and reverse stubs, no events.
fn Fixture() -> TempDir {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Schema(&Dir);

	Write_Dictionary(&Dir);

	Write_Stubs(&Dir);

	Root
}

/// Reads a JSON array pointer as strings.
fn Strings(Value:&Value, Pointer:&str) -> Vec<String> {
	Value
		.pointer(Pointer)
		.and_then(|Item| Item.as_array())
		.expect("array pointer")
		.iter()
		.map(|Item| Item.as_str().expect("string item").to_string())
		.collect()
}

/// Reads a numeric `/counts/<Name>` value.
fn Count(Value:&Value, Name:&str) -> Option<u64> {
	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}

/// Returns lowercase hex sha256 of a file's bytes.
fn Digest_File(Path:&Path) -> String {
	use sha2::Digest as _;

	let Bytes = std::fs::read(Path).expect("read digest input");

	let Hash = sha2::Sha256::digest(&Bytes);

	let mut Out = String::with_capacity(Hash.len() * 2);

	for Byte in Hash.iter() {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// Sorted snapshot of every file under `<Dir>/receipts` (relative path, text).
fn Receipts(Dir:&Path) -> Vec<(String, String)> {
	let Root = Dir.join("receipts");

	let mut Out:Vec<(String, String)> = Vec::new();

	if !Root.is_dir() {
		return Out;
	}

	let mut Entries:Vec<_> = std::fs::read_dir(&Root)
		.expect("read receipts")
		.flatten()
		.map(|Entry| Entry.path())
		.collect();

	Entries.sort();

	for Path in Entries {
		if Path.is_file() {
			let Relative = Path
				.strip_prefix(&Root)
				.expect("strip receipts root")
				.to_string_lossy()
				.to_string();

			Out.push((
				Relative,
				std::fs::read_to_string(&Path).expect("read receipt"),
			));
		}
	}

	Out
}

/// Proves declared/alias/field counts and match/mismatch/unexercised
/// classification, plus the `parity.json` top-level and count key sets.
#[test]
fn Classifies_Match_Mismatch_And_Unexercised() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Items = vec![
		Event("completionProvider", 4, 8, false),
		Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false),
		Event("hoverProvider", 2, 4, false),
		Event("hoverProvider", 2, 4, false),
		Event("VSCodeAPI/tasks/registerTaskProvider", 1, 0, true),
		Event("VSCodeAPI/tasks/fetchTasks", 3, 1, false),
		Event("VSCodeAPI/tasks/fetchTasks", 3, 2, false),
		Event("Node/fs/readFileSync", 1, 0, false),
	];

	Write_Events_Harness(&Dir, &Items);

	let Value = Parity::Fn(&Dir).expect("parity");

	// Declared = 2 schema methods (setNotebookTypeResolver,
	// registerHoverProvider) + 2 distinct dictionary surfaces; the dictionary's
	// full-path `VSCodeAPI/languages/registerHoverProvider` aliases the schema
	// method and is counted as `aliases`, and the 2 interface fields
	// (hoverProvider, completionProvider) are excluded and counted as
	// `fields`. Observed = 3: registerHoverProvider wins over the alias
	// (schema-first), plus fetchTasks and registerTaskProvider; the field
	// ports and Node port are unmatched and not declared.
	assert_eq!(Count(&Value, "declared"), Some(4));

	assert_eq!(Count(&Value, "aliases"), Some(1));

	assert_eq!(Count(&Value, "fields"), Some(2));

	assert_eq!(Count(&Value, "observed"), Some(3));

	assert_eq!(Count(&Value, "unexercised"), Some(1));

	assert_eq!(Count(&Value, "match"), Some(1));

	assert_eq!(Count(&Value, "expected"), Some(0));

	assert_eq!(Count(&Value, "mismatch"), Some(2));

	assert_eq!(
		Strings(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(Strings(&Value, "/match"), vec!["registerHoverProvider"]);

	assert!(Strings(&Value, "/expected").is_empty());

	assert_eq!(
		Strings(&Value, "/mismatch"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		Strings(&Value, "/unexercised"),
		vec!["setNotebookTypeResolver"]
	);

	let Top:BTreeSet<&str> = Value
		.as_object()
		.expect("object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		Top,
		BTreeSet::from([
			"aliases",
			"counts",
			"expected",
			"match",
			"mismatch",
			"unexercised"
		])
	);

	let CountKeys:BTreeSet<&str> = Value
		.get("counts")
		.and_then(|Item| Item.as_object())
		.expect("counts object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		CountKeys,
		BTreeSet::from([
			"aliases",
			"declared",
			"expected",
			"fields",
			"match",
			"mismatch",
			"observed",
			"unexercised"
		])
	);

	let Written =
		JSON::Read(&Dir.join("parity.json")).expect("parity.json parses");

	assert_eq!(Written, Value);
}

/// Proves interface field ports are excluded from declared and observed and
/// counted as `fields`.
#[test]
fn Interface_Fields_Are_Not_Declared_Surfaces() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Items = vec![
		Event("completionProvider", 4, 8, false),
		Event("hoverProvider", 2, 4, false),
	];

	Write_Events_Harness(&Dir, &Items);

	let Value = Parity::Fn(&Dir).expect("parity");

	// Only the two field-named ports are recorded; both are excluded from
	// declared and observed, so nothing is classified. The dictionary alias is
	// also excluded from declared and counted as `aliases`.
	assert_eq!(Count(&Value, "declared"), Some(4));

	assert_eq!(Count(&Value, "aliases"), Some(1));

	assert_eq!(Count(&Value, "fields"), Some(2));

	assert_eq!(Count(&Value, "observed"), Some(0));

	assert_eq!(Count(&Value, "unexercised"), Some(4));

	assert_eq!(Count(&Value, "match"), Some(0));

	assert_eq!(Count(&Value, "expected"), Some(0));

	assert_eq!(Count(&Value, "mismatch"), Some(0));

	assert_eq!(
		Strings(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert!(Strings(&Value, "/match").is_empty());

	assert!(Strings(&Value, "/expected").is_empty());

	assert!(Strings(&Value, "/mismatch").is_empty());

	assert_eq!(
		Strings(&Value, "/unexercised"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);
}

/// Proves full-path dictionary aliases of schema methods are excluded from
/// declared and counted as `aliases`, while distinct surfaces and bare
/// duplicates remain declared.
#[test]
fn Dictionary_Aliases_Are_Excluded_From_Declared() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	JSON::Write(
		&Dir.join("dictionary.json"),
		&json!({
			"surfaces": [
				// Alias of the schema callable method registerHoverProvider.
				"VSCodeAPI/languages/registerHoverProvider",
				// Final segment names an interface field, not a callable
				// method: a distinct dictionary surface, not an alias.
				"VSCodeAPI/languages/hoverProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks",
				// Bare duplicate of a schema method is deduplicated, not an
				// alias (aliases have a `/` path prefix).
				"registerHoverProvider"
			]
		}),
	)
	.expect("write dictionary.json");

	Write_Events_Harness(
		&Dir,
		&[Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	assert_eq!(Count(&Value, "declared"), Some(4));

	assert_eq!(Count(&Value, "aliases"), Some(1));

	assert_eq!(Count(&Value, "fields"), Some(2));

	assert_eq!(Count(&Value, "observed"), Some(1));

	assert_eq!(Count(&Value, "unexercised"), Some(3));

	assert_eq!(Count(&Value, "match"), Some(1));

	assert_eq!(
		Strings(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		Strings(&Value, "/unexercised"),
		vec![
			"VSCodeAPI/languages/hoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"setNotebookTypeResolver"
		]
	);

	assert_eq!(Strings(&Value, "/match"), vec!["registerHoverProvider"]);
}

/// Proves expected fuzz/ui/synthetic failure flows classify as `expected`,
/// while real errors with ok flows and conflicting duplicate `ResultBytes`
/// classify as `mismatch`.
#[test]
fn Expected_Failures_Are_Classified_Separately() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Items = vec![
		// Expected probe failures: fuzz/ui/synthetic fail flows.
		Event_Flow(
			"VSCodeAPI/languages/registerHoverProvider",
			4,
			0,
			true,
			"fuzz/fail",
		),
		Event_Flow("setNotebookTypeResolver", 2, 0, true, "ui/fail"),
		Event_Flow("VSCodeAPI/tasks/fetchTasks", 3, 0, true, "synthetic/fail"),
		// Expected failure alongside a successful call still counts expected.
		Event_Flow(
			"VSCodeAPI/tasks/registerTaskProvider",
			1,
			0,
			true,
			"fuzz/fail",
		),
		Event_Flow(
			"VSCodeAPI/tasks/registerTaskProvider",
			1,
			0,
			false,
			"fuzz/ok",
		),
	];

	Write_Events_Harness(&Dir, &Items);

	let Value = Parity::Fn(&Dir).expect("expected parity");

	assert_eq!(Count(&Value, "match"), Some(0));

	assert_eq!(Count(&Value, "expected"), Some(4));

	assert_eq!(Count(&Value, "mismatch"), Some(0));

	assert_eq!(
		Strings(&Value, "/expected"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"registerHoverProvider",
			"setNotebookTypeResolver"
		]
	);

	assert!(Strings(&Value, "/mismatch").is_empty());

	// Real error with an ok flow is a mismatch; duplicate conflicting
	// ResultBytes is a mismatch even with an ok flow.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Items = vec![
		Event_Flow(
			"VSCodeAPI/languages/registerHoverProvider",
			4,
			0,
			true,
			"flow",
		),
		Event_Flow("setNotebookTypeResolver", 2, 4, false, "flow"),
		Event_Flow("setNotebookTypeResolver", 2, 8, false, "flow"),
	];

	Write_Events_Harness(&Dir, &Items);

	let Value = Parity::Fn(&Dir).expect("real mismatch parity");

	assert_eq!(Count(&Value, "match"), Some(0));

	assert_eq!(Count(&Value, "expected"), Some(0));

	assert_eq!(Count(&Value, "mismatch"), Some(2));

	assert_eq!(
		Strings(&Value, "/mismatch"),
		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);
}

/// Proves `parity.json`, `receipts/Parity.json` and all receipts are
/// byte-identical across repeated runs.
#[test]
fn Deterministic_Output_Across_Runs() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Optional(&Dir);

	Write_Events_Harness(
		&Dir,
		&[
			Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false),
			Event("setNotebookTypeResolver", 2, 4, true),
			Event("VSCodeAPI/tasks/fetchTasks", 3, 1, false),
			Event("VSCodeAPI/tasks/fetchTasks", 3, 2, false),
		],
	);

	let First = Parity::Fn(&Dir).expect("first run");

	let FirstText = std::fs::read_to_string(Dir.join("parity.json"))
		.expect("first parity file");

	let FirstReceipt =
		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("first receipt");

	let FirstSnapshot = Receipts(&Dir);

	let Second = Parity::Fn(&Dir).expect("second run");

	let SecondText = std::fs::read_to_string(Dir.join("parity.json"))
		.expect("second parity file");

	let SecondReceipt =
		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("second receipt");

	let SecondSnapshot = Receipts(&Dir);

	assert_eq!(First, Second);

	assert_eq!(FirstText, SecondText);

	assert_eq!(FirstReceipt, SecondReceipt);

	assert_eq!(FirstSnapshot, SecondSnapshot);

	assert!(!FirstText.is_empty());

	assert!(!FirstReceipt.is_empty());
}

/// Proves receipts record the same counts and lowercase sha256 digests for
/// every present optional and required input.
#[test]
fn Receipts_Record_Present_Digests_And_Counts() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Optional(&Dir);

	Write_Events_Harness(
		&Dir,
		&[Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	let Receipt =
		JSON::Read(&Dir.join("receipts/Parity.json")).expect("receipt parses");

	assert_eq!(Receipt.get("counts"), Value.get("counts"));

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BTreeSet::from([
			"Harness/events.json",
			"coverage.json",
			"dictionary.json",
			"Map/Mountain.json",
			"reverse.json",
			"schema.json"
		])
	);

	for (Name, Item) in Digests.iter() {
		let Actual = Item.as_str().expect("digest string");

		assert_eq!(
			Actual,
			Digest_File(&Dir.join(Name)).as_str(),
			"digest drifted for {Name}"
		);

		assert_eq!(Actual.len(), 64);

		assert!(
			Actual.chars().all(|Char| {
				Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
			}),
			"digest not lowercase hex for {Name}: {Actual}"
		);
	}
}

/// Proves receipts include only files that are present.
#[test]
fn Receipts_Only_Include_Present_Files() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(
		&Dir,
		&[Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt =
		JSON::Read(&Dir.join("receipts/Parity.json")).expect("receipt parses");

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BTreeSet::from([
			"Harness/events.json",
			"dictionary.json",
			"schema.json"
		])
	);
}

/// Proves `Harness/events.json` takes precedence over root `events.json` and
/// the receipt digests only the file used.
#[test]
fn Prefers_Harness_Events_And_Falls_Back_To_Root_Events() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(
		&Dir,
		&[Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	JSON::Write(
		&Dir.join("events.json"),
		&json!([Event("setNotebookTypeResolver", 2, 4, false)]),
	)
	.expect("write root events");

	let Value = Parity::Fn(&Dir).expect("harness run");

	assert_eq!(Strings(&Value, "/match"), vec!["registerHoverProvider"]);

	let Receipt =
		JSON::Read(&Dir.join("receipts/Parity.json")).expect("receipt parses");

	assert!(Receipt.pointer("/digests/Harness~1events.json").is_some());

	assert!(Receipt.pointer("/digests/events.json").is_none());

	std::fs::remove_file(Dir.join("Harness").join("events.json"))
		.expect("remove harness events");

	let Value = Parity::Fn(&Dir).expect("root run");

	assert_eq!(Strings(&Value, "/match"), vec!["setNotebookTypeResolver"]);

	let Receipt =
		JSON::Read(&Dir.join("receipts/Parity.json")).expect("receipt parses");

	assert!(Receipt.pointer("/digests/events.json").is_some());

	assert!(Receipt.pointer("/digests/Harness~1events.json").is_none());
}

/// Proves missing schema, dictionary, events or reverse artifacts and
/// malformed events, schema, ports or reverse stubs are refused with the
/// expected error text.
#[test]
fn Refuses_Missing_Inputs_And_Invalid_Artifacts() {
	// Missing schema.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::remove_file(Dir.join("schema.json")).expect("remove schema");

	let Error = Parity::Fn(&Dir).expect_err("missing schema");

	assert!(Error.contains("Schema_Missing"), "unexpected error: {Error}");

	// Missing dictionary.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::remove_file(Dir.join("dictionary.json"))
		.expect("remove dictionary");

	let Error = Parity::Fn(&Dir).expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	// Missing events.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Error = Parity::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "unexpected error: {Error}");

	// Missing reverse artifacts.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::remove_dir_all(Dir.join("Reverse")).expect("remove reverse");

	let Error = Parity::Fn(&Dir).expect_err("missing reverse");

	assert!(Error.contains("Reverse_Missing"), "unexpected error: {Error}");

	// Malformed events.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	std::fs::create_dir_all(Dir.join("Harness")).expect("create harness dir");

	std::fs::write(Dir.join("Harness/events.json"), "{ not json")
		.expect("write bad events");

	let Error = Parity::Fn(&Dir).expect_err("bad events");

	assert!(Error.contains("events.json"), "unexpected error: {Error}");

	// Malformed schema.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::write(Dir.join("schema.json"), "{ not json")
		.expect("write bad schema");

	let Error = Parity::Fn(&Dir).expect_err("bad schema");

	assert!(Error.contains("schema.json"), "unexpected error: {Error}");

	// Event without a string Port.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[json!({ "Flow": "flow" })]);

	let Error = Parity::Fn(&Dir).expect_err("portless event");

	assert!(
		Error.contains("missing string `Port`"),
		"unexpected error: {Error}"
	);

	// Empty Port.
	Write_Events_Harness(&Dir, &[Event("", 1, 0, false)]);

	let Error = Parity::Fn(&Dir).expect_err("empty port");

	assert!(Error.contains("empty `Port`"), "unexpected error: {Error}");

	// Stub whose SURFACE disagrees with its file stem.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::write(
		Dir.join("Reverse/Mountain/Generated/hoverProvider.rs"),
		"pub const SURFACE: &str = \"completionProvider\";\n",
	)
	.expect("write bad stub");

	let Error = Parity::Fn(&Dir).expect_err("bad stub");

	assert!(
		Error.contains("Reverse_Stub_Invalid"),
		"unexpected error: {Error}"
	);

	// Missing schema-declared stub.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::remove_file(
		Dir.join("Reverse/Mountain/Generated/hoverProvider.rs"),
	)
	.expect("remove stub");

	let Error = Parity::Fn(&Dir).expect_err("missing stub");

	assert!(
		Error.contains("Reverse_Stub_Missing"),
		"unexpected error: {Error}"
	);
}
