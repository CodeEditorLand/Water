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
//!   `Parity.json`, `Replay.json` and receipts, present-file digests (including
//!   `Policy.json` when present) and events fallback.
//! - `Classifies_Match_Mismatch_And_Unexercised` also proves `Parity.json`
//!   carries `reference`/`candidate`/`independent`/`feasible`/`proven`/`status`
//!   metadata and no `replay` block, with behavioural parity marked
//!   `Not_Proven` because no independent comparison is performed.
//! - `Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts`,
//!   `Replay_Handles_Native_Miss_And_Ambiguity` and
//!   `Shortcuts_Propose_Pure_Deterministic_Surfaces` prove bounded
//!   `Args`/`Result` loading, replay counts/diffs in the separate `Replay.json`
//!   and `Shortcuts.json` proposals.
//! - `Refuses_Missing_Inputs_And_Invalid_Artifacts` proves missing schema,
//!   dictionary, events or reverse artifacts and malformed inputs/stubs return
//!   `Err`.
//! - `UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON`,
//!   `UI_Generate_Refuses_Malformed_Package_JSON`,
//!   `UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback` and
//!   `UI_Receipt_Refuses_Malformed_UI_JSON` prove deterministic scenario
//!   generation (dedupe/sort by `Id`, first package wins, counts) and the
//!   generated `UI.json` preference and refusal in the receipt.
//! - `Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port` proves
//!   observed gRPC ports (`ExtHostRPC/<numeric id>/$method`,
//!   `ExtHostRPC/<context>/$method`, `ExtHostRPC/<Shape>/$method`) normalize
//!   through the Coverage canonical-port mapping (`Protocol.json` `proxyOrder`
//!   / `shapeMethods`) to the declared `ExtHostRPC/<Shape>` surfaces.
//! - `MUST` fail the test when any count, list, ordering, digest or refusal
//!   drifts.
//!
//! ## Limits
//!
//! - Fixtures use synthetic schema, dictionary and reverse stubs, not a real
//!   Editor or generated Reverse tree.
//! - Only the `Parity.json` and `receipts/Parity.json` surfaces are asserted.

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
use ::Parity::Parity;
use Hosted::JSON;
use ::Schema::Schema::{Field, Interface, Method, Method_Param, Model};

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
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");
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

/// One recorded event row with bounded `Args`/`Result` text samples.
fn Event_Sample(Port:&str, Error:bool, Args:&str, Result:&str) -> Value {
	json!({
		"Args": Args,
		"ArgsBytes": Args.len(),
		"DurationMS": 0,
		"Error": Error,
		"Flow": "flow",
		"PID": 1,
		"Port": Port,
		"Result": Result,
		"ResultBytes": Result.len(),
		"Stack": [Port]
	})
}

/// Writes `<Dir>/Mountain/Configuration/Generated/Water/Surfaces.rs` with the
/// given `(Surface, Provider)` rows.
fn Write_Surfaces(Dir:&Path, Rows:&[(&str, &str)]) {
	let Path = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(Path.parent().expect("surfaces parent"))
		.expect("create generated dir");

	let mut Text = Hosted::Text::Builder::New();

	Text.Line("pub const SURFACES: &[Row] = &[");

	for (Surface, Provider) in Rows {
		Text.Line(&format!(
			"	Row {{ Surface: \"{Surface}\", Provider: \"{Provider}\" }},"
		));
	}

	Text.Line("];");

	std::fs::write(&Path, Text.Finish()).expect("write Surfaces.rs");
}

/// Appends a `NATIVE` handler table to `Surfaces.rs` with the given
/// `(Surface, Kind, Args, Result)` rows.
fn Write_Native(Dir:&Path, Rows:&[(&str, &str, &str, &str)]) {
	let Path = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	let Base = std::fs::read_to_string(&Path)
		.unwrap_or_else(|_| "pub const SURFACES: &[Row] = &[];\n".to_string());

	let mut Text = Hosted::Text::Builder::New();

	Text.Text(&Base);

	Text.Line("");

	Text.Line("pub const NATIVE: &[Handler] = &[");

	for (Surface, Kind, Args, Result) in Rows {
		Text.Line(&format!(
			"	Handler {{ Surface: \"{Surface}\", Kind: \"{Kind}\", Args: \
			 \"{Args}\", Result: \"{Result}\" }},"
		));
	}

	Text.Line("];");

	std::fs::write(&Path, Text.Finish())
		.expect("write Surfaces.rs Native table");
}

/// Writes `<Dir>/Harness/Events.json` in the drained shape
/// `{events, drained, targets}`.
fn Write_Events_Harness(Dir:&Path, Items:&[Value]) {
	let Path = Dir.join("Harness").join("Events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&Path,
		&json!({
			"drained": [{ "events": Items, "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness Events.json");
}

/// Writes the optional map, reverse and coverage files.
fn Write_Optional(Dir:&Path) {
	let Map = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(Map.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&Map, &json!({ "files": [], "route": "Mountain" }))
		.expect("write map");

	JSON::Write::Fn(&Dir.join("Reverse.json"), &json!({ "counts": {} }))
		.expect("write Reverse.json");

	JSON::Write::Fn(&Dir.join("Coverage.json"), &json!({ "counts": {} }))
		.expect("write Coverage.json");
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

	Hosted::Hex::Fn(&Hash)
}

/// Returns lowercase hex sha256 of `Text` bytes.
fn Digest_Bytes(Text:&str) -> String {
	Hosted::Digest::Bytes_Fn(Text.as_bytes())
}

/// Asserts a lowercase hex SHA-256 digest.
fn Assert_Digest(Text:&str, Label:&str) {
	assert_eq!(Text.len(), 64, "digest length drifted for {Label}");

	assert!(
		Text.chars().all(|Char| {
			Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
		}),
		"digest not lowercase hex for {Label}: {Text}"
	);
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
			Out.push((
				Path.strip_prefix(&Root)
					.expect("strip receipts root")
					.to_string_lossy()
					.to_string(),
				std::fs::read_to_string(&Path).expect("read receipt"),
			));
		}
	}

	Out
}

/// Proves declared/alias/field counts and match/mismatch/unexercised
/// classification, plus the `Parity.json` top-level and count key sets.
#[test]
fn Classifies_Match_Mismatch_And_Unexercised() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(
		&Dir,
		&vec![
			Event("completionProvider", 4, 8, false),
			Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false),
			Event("hoverProvider", 2, 4, false),
			Event("hoverProvider", 2, 4, false),
			Event("VSCodeAPI/tasks/registerTaskProvider", 1, 0, true),
			Event("VSCodeAPI/tasks/fetchTasks", 3, 1, false),
			Event("VSCodeAPI/tasks/fetchTasks", 3, 2, false),
			Event("Node/fs/readFileSync", 1, 0, false),
		],
	);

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

	let Top:BBTreeSet<&str> = Value
		.as_object()
		.expect("object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		Top,
		BBTreeSet::from([
			"aliases",
			"candidate",
			"counts",
			"expected",
			"feasible",
			"independent",
			"match",
			"mismatch",
			"proven",
			"reference",
			"status",
			"unexercised"
		])
	);

	assert_eq!(
		Value.get("reference").and_then(Value::as_str),
		Some("pinned VS Code")
	);

	assert_eq!(
		Value.get("candidate").and_then(Value::as_str),
		Some("emitted Rust")
	);

	assert_eq!(Value.get("independent").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("feasible").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("proven").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("status").and_then(Value::as_str), Some("Not_Proven"));

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let CountKeys:BBTreeSet<&str> = Value
		.get("counts")
		.and_then(|Item| Item.as_object())
		.expect("counts object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		CountKeys,
		BBTreeSet::from([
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

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Parity.json")).expect("Parity.json parses"),
		Value
	);
}

/// Proves interface field ports are excluded from declared and observed and
/// counted as `fields`.
#[test]
fn Interface_Fields_Are_Not_Declared_Surfaces() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(
		&Dir,
		&vec![
			Event("completionProvider", 4, 8, false),
			Event("hoverProvider", 2, 4, false),
		],
	);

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

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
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
	.expect("write Dictionary.json");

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

	Write_Events_Harness(
		&Dir,
		&vec![
			// Expected probe failures: fuzz/ui/synthetic fail flows.
			Event_Flow(
				"VSCodeAPI/languages/registerHoverProvider",
				4,
				0,
				true,
				"fuzz/fail",
			),
			Event_Flow("setNotebookTypeResolver", 2, 0, true, "ui/fail"),
			Event_Flow(
				"VSCodeAPI/tasks/fetchTasks",
				3,
				0,
				true,
				"synthetic/fail",
			),
			// Expected failure alongside a successful call still counts
			// expected.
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
		],
	);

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

	Write_Events_Harness(
		&Dir,
		&vec![
			Event_Flow(
				"VSCodeAPI/languages/registerHoverProvider",
				4,
				0,
				true,
				"flow",
			),
			Event_Flow("setNotebookTypeResolver", 2, 4, false, "flow"),
			Event_Flow("setNotebookTypeResolver", 2, 8, false, "flow"),
		],
	);

	let Value = Parity::Fn(&Dir).expect("real mismatch parity");

	assert_eq!(Count(&Value, "match"), Some(0));

	assert_eq!(Count(&Value, "expected"), Some(0));

	assert_eq!(Count(&Value, "mismatch"), Some(2));

	assert_eq!(
		Strings(&Value, "/mismatch"),
		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);
}

/// Proves `Parity.json`, `receipts/Parity.json` and all receipts are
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

	let FirstText = std::fs::read_to_string(Dir.join("Parity.json"))
		.expect("first parity file");

	let FirstReceipt =
		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("first receipt");

	let FirstReplay = std::fs::read_to_string(Dir.join("Replay.json"))
		.expect("first replay file");

	assert_eq!(First, Parity::Fn(&Dir).expect("second run"));

	assert_eq!(
		FirstText,
		std::fs::read_to_string(Dir.join("Parity.json"))
			.expect("second parity file")
	);

	assert_eq!(
		FirstReceipt,
		std::fs::read_to_string(Dir.join("receipts/Parity.json"))
			.expect("second receipt")
	);

	assert_eq!(
		FirstReplay,
		std::fs::read_to_string(Dir.join("Replay.json"))
			.expect("second replay file")
	);

	assert_eq!(Receipts(&Dir), Receipts(&Dir));

	assert!(!FirstText.is_empty());

	assert!(!FirstReceipt.is_empty());

	assert!(!FirstReplay.is_empty());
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

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert_eq!(Receipt.get("counts"), Value.get("counts"));

	for Key in [
		"candidate",
		"feasible",
		"independent",
		"proven",
		"reference",
		"status",
	] {
		assert_eq!(
			Receipt.get(Key),
			Value.get(Key),
			"receipt metadata drifted for {Key}"
		);
	}

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Coverage.json",
			"Dictionary.json",
			"Map/Mountain.json",
			"Reverse.json",
			"Schema.json"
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

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Dictionary.json",
			"Schema.json"
		])
	);
}

/// Proves `Harness/Events.json` takes precedence over root `Events.json` and
/// the receipt digests only the file used.
#[test]
fn Prefers_Harness_Events_And_Falls_Back_To_Root_Events() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(
		&Dir,
		&[Event("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	JSON::Write::Fn(
		&Dir.join("Events.json"),
		&json!([Event("setNotebookTypeResolver", 2, 4, false)]),
	)
	.expect("write root events");

	assert_eq!(
		Strings(&Parity::Fn(&Dir).expect("harness run"), "/match"),
		vec!["registerHoverProvider"]
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.pointer("/digests/Harness~1Events.json").is_some());

	assert!(Receipt.pointer("/digests/Events.json").is_none());

	std::fs::remove_file(Dir.join("Harness").join("Events.json"))
		.expect("remove harness events");

	assert_eq!(
		Strings(&Parity::Fn(&Dir).expect("root run"), "/match"),
		vec!["setNotebookTypeResolver"]
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.pointer("/digests/Events.json").is_some());

	assert!(Receipt.pointer("/digests/Harness~1Events.json").is_none());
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

	std::fs::remove_file(Dir.join("Schema.json")).expect("remove schema");

	let Error = Parity::Fn(&Dir).expect_err("missing schema");

	assert!(Error.contains("Schema_Missing"), "unexpected error: {Error}");

	// Missing dictionary.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::remove_file(Dir.join("Dictionary.json"))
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

	std::fs::write(Dir.join("Harness/Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Parity::Fn(&Dir).expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	// Malformed schema.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	std::fs::write(Dir.join("Schema.json"), "{ not json")
		.expect("write bad schema");

	let Error = Parity::Fn(&Dir).expect_err("bad schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");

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

	// Malformed Surfaces.rs.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &[Event("completionProvider", 4, 8, false)]);

	let Surfaces = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(Surfaces.parent().expect("surfaces parent"))
		.expect("create generated dir");

	std::fs::write(&Surfaces, "pub const SURFACES: &[Row] = &[")
		.expect("write bad Surfaces.rs");

	let Error = Parity::Fn(&Dir).expect_err("bad surfaces");

	assert!(Error.contains("Surfaces.rs"), "unexpected error: {Error}");
}

/// Proves bounded `Args`/`Result` samples load into replay and every provider
/// outcome is counted and diffed, while `Shortcuts.json` is written.
#[test]
fn Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Surfaces(
		&Dir,
		&[
			("registerHoverProvider", "Native"),
			("setNotebookTypeResolver", "Discard"),
			("VSCodeAPI/tasks/fetchTasks", "Relay"),
			("VSCodeAPI/tasks/registerTaskProvider", "Passthrough"),
		],
	);

	Write_Events_Harness(
		&Dir,
		&vec![
			Event_Sample(
				"VSCodeAPI/languages/registerHoverProvider",
				false,
				"{\"a\":1}",
				"{\"ok\":true}",
			),
			Event_Sample(
				"VSCodeAPI/languages/registerHoverProvider",
				false,
				"{\"b\":2}",
				"{\"ok\":false}",
			),
			Event_Sample(
				"VSCodeAPI/languages/registerHoverProvider",
				false,
				"",
				"",
			),
			Event_Sample("setNotebookTypeResolver", false, "[]", ""),
			Event_Sample("setNotebookTypeResolver", false, "[1]", "x"),
			Event_Sample("VSCodeAPI/tasks/fetchTasks", false, "{}", "r"),
			Event_Sample(
				"VSCodeAPI/tasks/registerTaskProvider",
				false,
				"q",
				"r",
			),
			Event_Sample(
				"VSCodeAPI/tasks/registerTaskProvider",
				true,
				"err",
				"boom",
			),
		],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let Replay =
		JSON::Read::Fn(&Dir.join("Replay.json")).expect("Replay.json parses");

	assert_eq!(
		Replay.get("basis").and_then(Value::as_str),
		Some("recorded_samples_vs_generated_native_table")
	);

	assert_eq!(Replay.pointer("/counts/args").and_then(Value::as_u64), Some(6));

	assert_eq!(
		Replay.pointer("/counts/match").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/mismatch").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped").and_then(Value::as_u64),
		Some(2)
	);

	let Diffs =
		Replay.get("diffs").and_then(Value::as_array).expect("diffs array");

	assert_eq!(Diffs.len(), 3);

	let Surfaces:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Surface").and_then(Value::as_str).expect("diff surface")
		})
		.collect();

	assert_eq!(
		Surfaces,
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Diffs[0].get("Replayed").and_then(Value::as_str),
		Some("Err:Relay:VSCodeAPI/tasks/fetchTasks")
	);

	assert_eq!(
		Diffs[1].get("Replayed").and_then(Value::as_str),
		Some("Err:Passthrough:VSCodeAPI/tasks/registerTaskProvider")
	);

	assert_eq!(Diffs[2].get("Replayed").and_then(Value::as_str), Some(""));

	assert_eq!(
		Diffs[0].get("Class").and_then(Value::as_str),
		Some("Provider_Relay")
	);

	assert_eq!(Diffs[0].get("Expected").and_then(Value::as_bool), Some(true));

	assert_eq!(
		Diffs[1].get("Class").and_then(Value::as_str),
		Some("Provider_Passthrough")
	);

	assert_eq!(Diffs[1].get("Expected").and_then(Value::as_bool), Some(true));

	assert_eq!(
		Diffs[2].get("Class").and_then(Value::as_str),
		Some("Provider_Discard")
	);

	assert_eq!(Diffs[2].get("Expected").and_then(Value::as_bool), Some(false));

	assert_eq!(
		Replay.pointer("/counts/expected").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped_error").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped_args").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Passthrough").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Relay").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Discard").and_then(Value::as_u64),
		Some(1)
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.get("replay").is_none(), "receipt must not carry replay");

	assert_eq!(Receipt.get("reference"), Value.get("reference"));

	assert_eq!(Receipt.get("candidate"), Value.get("candidate"));

	assert_eq!(Receipt.get("independent"), Value.get("independent"));

	assert_eq!(Receipt.get("feasible"), Value.get("feasible"));

	assert_eq!(Receipt.get("proven"), Value.get("proven"));

	assert_eq!(Receipt.get("status"), Value.get("status"));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Shortcuts.json"))
			.expect("shortcuts parses")
			.pointer("/counts/proposed")
			.and_then(Value::as_u64),
		Some(0)
	);
}

/// Proves `Native` replays to `Native_Ambiguous` on conflicting recorded
/// results for one `Args` and `Native_Miss` when no non-error result exists.
#[test]
fn Replay_Handles_Native_Miss_And_Ambiguity() {
	use bbtree::unsync::BBTreeMap;
	use ::Parity::Parity::{Record, Replay};

	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Surfaces(&Dir, &[("S", "Native")]);

	let mut Events:BBTreeMap<String, Vec<Record::Struct>> = BBTreeMap::new();

	Events.insert(
		"S".to_string(),
		vec![
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:2,
				Error:false,
				Flow:String::new(),
				Args:"a".to_string(),
				Result:"r1".to_string(),
			},
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:2,
				Error:false,
				Flow:String::new(),
				Args:"a".to_string(),
				Result:"r2".to_string(),
			},
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:0,
				Error:false,
				Flow:String::new(),
				Args:"c".to_string(),
				Result:String::new(),
			},
		],
	);

	let Value = Replay::Fn(&Dir, &Events).expect("replay");

	assert_eq!(
		Value.get("basis").and_then(Value::as_str),
		Some("recorded_samples_vs_generated_native_table")
	);

	assert_eq!(Value.pointer("/counts/args").and_then(Value::as_u64), Some(3));

	assert_eq!(Value.pointer("/counts/match").and_then(Value::as_u64), Some(0));

	assert_eq!(
		Value.pointer("/counts/mismatch").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Value.pointer("/counts/skipped").and_then(Value::as_u64),
		Some(0)
	);

	let Diffs =
		Value.get("diffs").and_then(Value::as_array).expect("diffs array");

	let Replayed:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Replayed").and_then(Value::as_str).expect("replayed text")
		})
		.collect();

	assert_eq!(
		Replayed,
		vec!["Err:Native_Ambiguous", "Err:Native_Ambiguous", "Err:Native_Miss"]
	);

	let Classes:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Class").and_then(Value::as_str).expect("diff class")
		})
		.collect();

	assert_eq!(
		Classes,
		vec!["Native_Ambiguous", "Native_Ambiguous", "Native_Miss"]
	);

	assert_eq!(
		Value.pointer("/counts/expected").and_then(Value::as_u64),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/classes/Native_Ambiguous").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/classes/Native_Miss").and_then(Value::as_u64),
		Some(1)
	);
}

/// Proves replay consults the generated `NATIVE` handler table: a single table
/// result wins over conflicting recorded rows, duplicate table results are
/// ambiguous, missing table entries are misses, and a `Native` surface absent
/// from the table falls back to the recorded index.
#[test]
fn Replay_Consults_Generated_Native_Table() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Dictionary = Dir.join("Dictionary.json");

	let mut Dictionary_Value =
		JSON::Read::Fn(&Dictionary).expect("dictionary parses");

	Dictionary_Value
		.get_mut("surfaces")
		.and_then(Value::as_array_mut)
		.expect("dictionary surfaces")
		.extend([json!("S"), json!("T")]);

	JSON::Write::Fn(&Dictionary, &Dictionary_Value).expect("write dictionary");

	Write_Surfaces(&Dir, &[("S", "Native"), ("T", "Native")]);

	Write_Native(
		&Dir,
		&[
			("S", "pure", "a", "r1"),
			("S", "pure", "b", "r1"),
			("S", "pure", "b", "r2"),
		],
	);

	Write_Events_Harness(
		&Dir,
		&vec![
			Event_Sample("S", false, "a", "r1"),
			Event_Sample("S", false, "a", "other"),
			Event_Sample("S", false, "b", "r1"),
			Event_Sample("S", false, "c", "r"),
			Event_Sample("T", false, "x", "y"),
		],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let Replay =
		JSON::Read::Fn(&Dir.join("Replay.json")).expect("Replay.json parses");

	assert_eq!(Replay.pointer("/counts/args").and_then(Value::as_u64), Some(5));

	assert_eq!(
		Replay.pointer("/counts/match").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Replay.pointer("/counts/mismatch").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped").and_then(Value::as_u64),
		Some(0)
	);

	let Diffs =
		Replay.get("diffs").and_then(Value::as_array).expect("diffs array");

	let Replayed:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Replayed").and_then(Value::as_str).expect("replayed text")
		})
		.collect();

	assert_eq!(Replayed, vec!["r1", "Err:Native_Ambiguous", "Err:Native_Miss"]);
}

/// Proves `Shortcuts.json` proposes only `Pure` surfaces with deterministic
/// sampled calls, assigns namespace kinds and digests `Policy.json`.
#[test]
fn Shortcuts_Propose_Pure_Deterministic_Surfaces() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/commands/customCommand",
				"VSCodeAPI/languages/customGrammar",
				"VSCodeAPI/configuration/customDefault",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/conflict",
				"VSCodeAPI/tasks/failing"
			]
		}),
	)
	.expect("write Dictionary.json");

	JSON::Write::Fn(
		&Dir.join("Policy.json"),
		&json!({
			"surfaces": [
				{ "Effect": "Pure", "Surface": "VSCodeAPI/commands/customCommand" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/languages/customGrammar" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/configuration/customDefault" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/fetchTasks" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/conflict" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/failing" },
				{ "Effect": "Read", "Surface": "VSCodeAPI/tasks/registerTaskProvider" }
			]
		}),
	)
	.expect("write Policy.json");

	Write_Events_Harness(
		&Dir,
		&vec![
			Event_Sample(
				"VSCodeAPI/commands/customCommand",
				false,
				"{\"x\":1}",
				"{\"y\":2}",
			),
			Event_Sample(
				"VSCodeAPI/commands/customCommand",
				false,
				"{\"x\":1}",
				"{\"y\":2}",
			),
			Event_Sample("VSCodeAPI/languages/customGrammar", false, "g", "ok"),
			Event_Sample(
				"VSCodeAPI/configuration/customDefault",
				false,
				"d",
				"ok",
			),
			Event_Sample("VSCodeAPI/tasks/fetchTasks", false, "f", "ok"),
			Event_Sample("VSCodeAPI/tasks/fetchTasks", false, "", ""),
			Event_Sample("VSCodeAPI/tasks/conflict", false, "c", "1"),
			Event_Sample("VSCodeAPI/tasks/conflict", false, "c", "2"),
			Event_Sample("VSCodeAPI/tasks/failing", false, "e", "ok"),
			Event_Sample("VSCodeAPI/tasks/failing", true, "e", ""),
			Event_Sample(
				"VSCodeAPI/tasks/registerTaskProvider",
				false,
				"r",
				"ok",
			),
		],
	);

	let _ = Parity::Fn(&Dir).expect("parity");

	let Shortcuts =
		JSON::Read::Fn(&Dir.join("Shortcuts.json")).expect("shortcuts parses");

	assert_eq!(
		Shortcuts.pointer("/counts/proposed").and_then(Value::as_u64),
		Some(4)
	);

	assert_eq!(
		Shortcuts.pointer("/counts/entries").and_then(Value::as_u64),
		Some(4)
	);

	let List = Shortcuts
		.get("shortcuts")
		.and_then(Value::as_array)
		.expect("shortcuts array");

	let Pairs:Vec<(&str, &str)> = List
		.iter()
		.map(|Item| {
			(
				Item.get("Surface").and_then(Value::as_str).expect("surface"),
				Item.get("Kind").and_then(Value::as_str).expect("kind"),
			)
		})
		.collect();

	assert_eq!(
		Pairs,
		vec![
			("VSCodeAPI/commands/customCommand", "handler"),
			("VSCodeAPI/configuration/customDefault", "default"),
			("VSCodeAPI/languages/customGrammar", "grammar"),
			("VSCodeAPI/tasks/fetchTasks", "pure")
		]
	);

	let Fetch = &List[3];

	assert_eq!(Fetch.get("Provider").and_then(Value::as_str), Some("Native"));

	let Entries =
		Fetch.get("Entries").and_then(Value::as_array).expect("entries array");

	assert_eq!(Entries.len(), 1);

	assert_eq!(Entries[0].get("Args").and_then(Value::as_str), Some("f"));

	assert_eq!(Entries[0].get("Result").and_then(Value::as_str), Some("ok"));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
			.expect("receipt parses")
			.pointer("/digests/Policy.json")
			.and_then(Value::as_str)
			.expect("Policy.json digest"),
		Digest_File(&Dir.join("Policy.json")).as_str()
	);
}

/// Proves the differential receipt records the fixed seeds, parity counts,
/// policy counts, input digests and deterministic repeated output.
#[test]
fn Differential_Receipt_Records_Seeds_Digests_And_Counts() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Surfaces(
		&Dir,
		&[
			("registerHoverProvider", "Native"),
			("setNotebookTypeResolver", "Discard"),
			("VSCodeAPI/tasks/fetchTasks", "Relay"),
			("VSCodeAPI/tasks/registerTaskProvider", "Passthrough"),
		],
	);

	JSON::Write::Fn(
		&Dir.join("Policy.json"),
		&json!({
			"surfaces": [
				{
					"Effect": "Pure",
					"Strategy": "Cache",
					"Surface": "registerHoverProvider"
				},
				{
					"Effect": "Read",
					"Strategy": "Direct",
					"Surface": "VSCodeAPI/tasks/fetchTasks"
				}
			]
		}),
	)
	.expect("write Policy.json");

	Write_Events_Harness(
		&Dir,
		&[
			Event_Sample(
				"VSCodeAPI/languages/registerHoverProvider",
				false,
				"a",
				"r",
			),
			Event_Sample("setNotebookTypeResolver", false, "b", "r"),
			Event_Sample("VSCodeAPI/tasks/fetchTasks", false, "c", "r"),
			Event_Sample(
				"VSCodeAPI/tasks/registerTaskProvider",
				false,
				"d",
				"r",
			),
		],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("differential receipt parses");

	assert_eq!(
		Receipt.pointer("/counts/seeds").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Receipt.pointer("/counts/events").and_then(Value::as_u64),
		Some(4)
	);

	assert_eq!(
		Receipt.pointer("/counts/calls").and_then(Value::as_u64),
		Some(12)
	);

	assert_eq!(
		Receipt.pointer("/counts/cases").and_then(Value::as_u64),
		Some(12)
	);

	assert_eq!(
		Receipt.pointer("/seed/primary").and_then(Value::as_u64),
		Some(459)
	);

	assert_eq!(
		Receipt.pointer("/seed/sample").and_then(Value::as_u64),
		Some(96)
	);

	assert_eq!(
		Receipt
			.pointer("/seed/fixed")
			.and_then(Value::as_array)
			.expect("fixed seeds array")
			.iter()
			.filter_map(Value::as_u64)
			.collect::<Vec<u64>>(),
		vec![459, 7, 20261220]
	);

	assert_eq!(
		Receipt.pointer("/gap/feasible").and_then(Value::as_bool),
		Some(false)
	);

	for Key in ["upstream", "tiles", "chains", "reason"] {
		assert!(
			!Receipt
				.pointer(&format!("/gap/{Key}"))
				.and_then(Value::as_str)
				.expect("gap field")
				.is_empty(),
			"empty gap field {Key}"
		);
	}

	assert_eq!(Receipt.get("parity"), Value.get("counts"));

	assert_eq!(
		Receipt.pointer("/policy/present").and_then(Value::as_bool),
		Some(true)
	);

	assert_eq!(
		Receipt.pointer("/policy/surfaces").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/policy/strategies/Cache").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/policy/effects/Pure").and_then(Value::as_u64),
		Some(1)
	);

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	let Seed_Ids:Vec<u64> = Seeds
		.iter()
		.map(|Item| Item.get("seed").and_then(Value::as_u64).expect("seed"))
		.collect();

	assert_eq!(Seed_Ids, vec![459, 7, 20261220]);

	for Item in Seeds.iter() {
		Assert_Digest(
			Item.get("digest").and_then(Value::as_str).expect("seed digest"),
			"seed digest",
		);
	}

	let Cases =
		Receipt.get("cases").and_then(Value::as_array).expect("cases array");

	assert_eq!(Cases.len(), 12);

	for Item in Cases.iter() {
		for Key in ["ArgsDigest", "Digest", "TileDigest", "UpstreamDigest"] {
			let Digest = Item
				.get(Key)
				.and_then(Value::as_str)
				.expect("case digest field");

			Assert_Digest(Digest, Key);
		}

		assert!(Item.get("Seed").and_then(Value::as_u64).is_some());

		assert!(Item.get("Surface").and_then(Value::as_str).is_some());

		assert!(Item.get("Match").and_then(Value::as_bool).is_some());

		assert!(Item.get("Kinds").and_then(Value::as_array).is_some());
	}

	let Digests = Receipt
		.get("digests")
		.and_then(Value::as_object)
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Parity.json",
			"Policy.json",
			"cases",
			"surfaces"
		])
	);

	for (Key, Name) in [
		("Harness/Events.json", "Harness/Events.json"),
		("Parity.json", "Parity.json"),
		("Policy.json", "Policy.json"),
		("surfaces", "Mountain/Configuration/Generated/Water/Surfaces.rs"),
	] {
		assert_eq!(
			Digests.get(Key).and_then(Value::as_str),
			Some(Digest_File(&Dir.join(Name)).as_str()),
			"digest drifted for {Key}"
		);
	}

	assert_eq!(
		Digests.get("cases").and_then(Value::as_str),
		Some(
			Digest_Bytes(
				&serde_json::to_string(Receipt.get("cases").unwrap())
					.expect("cases serialize")
			)
			.as_str()
		)
	);

	let First = std::fs::read_to_string(Dir.join("receipts/Differential.json"))
		.expect("first differential receipt");

	let _ = Parity::Fn(&Dir).expect("second parity");

	assert_eq!(
		First,
		std::fs::read_to_string(Dir.join("receipts/Differential.json"))
			.expect("second differential receipt")
	);
}

/// Proves differential cases are seeded, bounded, deterministic, digest each
/// seed and classify result/error/chain diffs plus expected failures.
#[test]
fn Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Surfaces(
		&Dir,
		&[
			("registerHoverProvider", "Native"),
			("setNotebookTypeResolver", "Discard"),
		],
	);

	Write_Native(&Dir, &[("registerHoverProvider", "pure", "a", "r")]);

	let Error_Row = json!({
		"Args": "b",
		"ArgsBytes": 1,
		"DurationMS": 0,
		"Error": false,
		"Flow": "flow",
		"PID": 1,
		"Port": "registerHoverProvider",
		"Result": "other",
		"ResultBytes": 5,
		"Stack": ["registerHoverProvider"]
	});

	Write_Events_Harness(
		&Dir,
		&[
			json!({
				"Args": "a",
				"ArgsBytes": 1,
				"DurationMS": 0,
				"Error": false,
				"Flow": "flow",
				"PID": 1,
				"Port": "registerHoverProvider",
				"Result": "r",
				"ResultBytes": 1,
				"Stack": ["registerHoverProvider"]
			}),
			Error_Row,
			json!({
				"Args": "e",
				"ArgsBytes": 1,
				"DurationMS": 0,
				"Error": true,
				"Flow": "fuzz/fail",
				"PID": 1,
				"Port": "VSCodeAPI/tasks/fetchTasks",
				"Result": "boom",
				"ResultBytes": 4,
				"Stack": ["VSCodeAPI/tasks/fetchTasks"]
			}),
		],
	);

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("differential receipt parses");

	assert_eq!(Count(&Receipt, "events"), Some(3));

	assert_eq!(Count(&Receipt, "calls"), Some(9));

	assert_eq!(Count(&Receipt, "cases"), Some(9));

	assert!(Count(&Receipt, "expected").unwrap_or(0) > 0);

	let Cases =
		Receipt.get("cases").and_then(Value::as_array).expect("cases array");

	assert_eq!(Cases.len(), 9);

	let Kinds_Of = |Item:&Value| -> Vec<String> {
		Item.get("Kinds")
			.and_then(Value::as_array)
			.expect("kinds array")
			.iter()
			.filter_map(Value::as_str)
			.map(str::to_string)
			.collect()
	};

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("registerHoverProvider")
			&& Item.get("Match").and_then(Value::as_bool) == Some(true)
			&& Kinds_Of(Item).is_empty()
	}));

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("registerHoverProvider")
			&& Item.get("Match").and_then(Value::as_bool) == Some(false)
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Result")
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Error")
	}));

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("VSCodeAPI/tasks/fetchTasks")
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Chain")
	}));

	assert_eq!(
		Receipt.pointer("/classes/Native_Mismatch").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/classes/Expected_Failure").and_then(Value::as_u64),
		Some(2)
	);

	let Diffs =
		Receipt.get("diffs").and_then(Value::as_array).expect("diffs array");

	assert!(
		Diffs.iter().all(|Item| {
			Item.get("Class").and_then(Value::as_str).is_some()
		})
	);

	assert!(Diffs.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("VSCodeAPI/tasks/fetchTasks")
			&& Item.get("Class").and_then(Value::as_str)
				== Some("Expected_Failure")
			&& Item.get("Expected").and_then(Value::as_bool) == Some(true)
	}));

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	assert_eq!(Seeds.len(), 3);

	let Seed_Digests:Vec<&str> = Seeds
		.iter()
		.map(|Item| {
			let Digest = Item
				.get("digest")
				.and_then(Value::as_str)
				.expect("seed digest");

			Assert_Digest(Digest, "seed digest");

			Digest
		})
		.collect();

	assert_ne!(Seed_Digests[0], Seed_Digests[1]);

	// Bounded sampling: 120 calls cap at SAMPLE (96) per fixed seed.
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	Write_Events_Harness(&Dir, &{
		let Eliminated:Vec<Value> = (0..120)
			.map(|Index| {
				Event_Sample(
					"VSCodeAPI/languages/registerHoverProvider",
					false,
					&format!("a{Index}"),
					"r",
				)
			})
			.collect();

		Eliminated
	});

	let _ = Parity::Fn(&Dir).expect("bounded parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("bounded differential receipt parses");

	assert_eq!(Count(&Receipt, "events"), Some(120));

	assert_eq!(Count(&Receipt, "calls"), Some(288));

	assert_eq!(Count(&Receipt, "cases"), Some(288));

	assert_eq!(
		Receipt
			.get("cases")
			.and_then(Value::as_array)
			.expect("cases array")
			.len(),
		288
	);

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	for Seed in Seeds.iter() {
		assert_eq!(Seed.get("calls").and_then(Value::as_u64), Some(96));

		Assert_Digest(
			Seed.get("digest").and_then(Value::as_str).expect("seed digest"),
			"bounded seed digest",
		);
	}

	let Cases_Text = serde_json::to_string(Receipt.get("cases").unwrap())
		.expect("cases serialize");

	assert_eq!(
		Receipt.pointer("/digests/cases").and_then(Value::as_str),
		Some(Digest_Bytes(&Cases_Text).as_str())
	);
}

/// Proves the UI receipt derives scenarios from the water-probe package
/// contributions and records `ui/ok` / `ui/fail` steps, flows, PIDs, failures
/// and scenario coverage.
#[test]
fn UI_Receipt_Records_Scenarios_And_UI_Events() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Harness/Extension/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.hello", "title": "Water Hello" }
				],
				"menus": {
					"view/title": [
						{ "command": "water.hello", "when": "view == water" }
					]
				},
				"views": {
					"water": [
						{ "id": "water.view", "name": "Water View" }
					]
				}
			}
		}),
	)
	.expect("write water-probe package.json");

	Write_Events_Harness(
		&Dir,
		&[
			json!({
				"Args": "command:water.hello",
				"ArgsBytes": 18,
				"DurationMS": 1,
				"Error": false,
				"Flow": "ui/ok",
				"PID": 42,
				"Port": "VSCodeAPI/commands/executeCommand",
				"Result": "ok",
				"ResultBytes": 2,
				"Stack": []
			}),
			json!({
				"Args": "view:water:water.view",
				"ArgsBytes": 21,
				"DurationMS": 1,
				"Error": true,
				"Flow": "ui/fail",
				"PID": 42,
				"Port": "VSCodeAPI/window/showInformationMessage",
				"Result": "boom",
				"ResultBytes": 4,
				"Stack": []
			}),
			Event("VSCodeAPI/tasks/fetchTasks", 1, 1, false),
		],
	);

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/UI.json"))
		.expect("UI receipt parses");

	assert_eq!(Count(&Receipt, "ok"), Some(1));

	assert_eq!(Count(&Receipt, "fail"), Some(1));

	assert_eq!(Count(&Receipt, "scenarios"), Some(3));

	assert_eq!(Count(&Receipt, "steps"), Some(2));

	assert_eq!(Count(&Receipt, "observed"), Some(2));

	assert_eq!(Count(&Receipt, "missing"), Some(1));

	assert_eq!(Count(&Receipt, "surfaces"), Some(2));

	assert_eq!(
		Receipt.pointer("/flows/ui~1ok").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/flows/ui~1fail").and_then(Value::as_u64),
		Some(1)
	);

	let Pids:Vec<u64> = Receipt
		.get("pids")
		.and_then(Value::as_array)
		.expect("pids array")
		.iter()
		.map(|Item| Item.as_u64().expect("pid"))
		.collect();

	assert_eq!(Pids, vec![42]);

	assert_eq!(
		Strings(&Receipt, "/observed"),
		vec!["command:water.hello", "view:water:water.view"]
	);

	assert_eq!(
		Strings(&Receipt, "/missing"),
		vec!["menu:view/title:water.hello"]
	);

	assert!(Strings(&Receipt, "/extra").is_empty());

	let Scenarios = Receipt
		.get("scenarios")
		.and_then(Value::as_array)
		.expect("scenarios array");

	let Scenario_Ids:Vec<&str> = Scenarios
		.iter()
		.map(|Item| Item.get("Id").and_then(Value::as_str).expect("id"))
		.collect();

	assert_eq!(
		Scenario_Ids,
		vec![
			"command:water.hello",
			"menu:view/title:water.hello",
			"view:water:water.view"
		]
	);

	let Failures = Receipt
		.get("failures")
		.and_then(Value::as_array)
		.expect("failures array");

	assert_eq!(Failures.len(), 1);

	assert_eq!(
		Failures[0].get("Step").and_then(Value::as_str),
		Some("view:water:water.view")
	);

	assert_eq!(
		Failures[0].get("Surface").and_then(Value::as_str),
		Some("VSCodeAPI/window/showInformationMessage")
	);

	assert_eq!(
		Failures[0].get("Flow").and_then(Value::as_str),
		Some("ui/fail")
	);

	assert_eq!(Failures[0].get("Error").and_then(Value::as_str), Some("boom"));

	assert!(
		Receipt
			.get("source")
			.and_then(Value::as_str)
			.expect("source")
			.ends_with("Harness/Extension/package.json")
	);
}

/// Proves the cross-process receipt groups flows by PID, classifies process
/// kinds and splits CDP versus renderer targets from run metadata.
#[test]
fn CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Row = |Port:&str, Flow:&str, Pid:u64| {
		json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": Pid,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Items = vec![
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 11),
		Row("Node/child_process/spawn", "child/1", 10),
		Row("Node/worker_threads/Worker", "worker/1", 12),
		Row("MessagePort/postMessage", "port/1", 10),
		Row("CDP/Runtime.evaluate", "cdp/1", 10),
		Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
		Row("Node/fs/readFileSync", "flow", 10),
	];

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"drained": [{
				"events": Items.clone(),
				"target": "ws://127.0.0.1:9231/a"
			}],
			"events": Items,
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write events metadata");

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(Count(&Receipt, "events"), Some(8));

	assert_eq!(Count(&Receipt, "flows"), Some(7));

	assert_eq!(Count(&Receipt, "pids"), Some(3));

	assert_eq!(Count(&Receipt, "crossProcessFlows"), Some(1));

	assert_eq!(Count(&Receipt, "rpc"), Some(2));

	assert_eq!(Count(&Receipt, "child"), Some(1));

	assert_eq!(Count(&Receipt, "worker"), Some(1));

	assert_eq!(Count(&Receipt, "messageport"), Some(1));

	assert_eq!(Count(&Receipt, "cdp"), Some(1));

	assert_eq!(Count(&Receipt, "renderer"), Some(1));

	assert_eq!(Count(&Receipt, "inprocess"), Some(1));

	assert_eq!(Count(&Receipt, "targets"), Some(2));

	assert_eq!(Strings(&Receipt, "/crossProcessFlows"), vec!["rpc/1"]);

	let Flows =
		Receipt.get("flows").and_then(Value::as_array).expect("flows array");

	assert_eq!(Flows.len(), 7);

	let RPC = Flows
		.iter()
		.find(|Item| Item.get("Flow").and_then(Value::as_str) == Some("rpc/1"))
		.expect("rpc flow");

	assert_eq!(RPC.get("Events").and_then(Value::as_u64), Some(2));

	assert_eq!(
		RPC.get("PIDs")
			.and_then(Value::as_array)
			.expect("flow pids")
			.iter()
			.filter_map(Value::as_u64)
			.collect::<Vec<u64>>(),
		vec![10, 11]
	);

	assert_eq!(
		RPC.get("Kinds")
			.and_then(Value::as_array)
			.expect("flow kinds")
			.iter()
			.filter_map(Value::as_str)
			.collect::<Vec<&str>>(),
		vec!["RPC"]
	);

	assert_eq!(
		RPC.get("Surfaces")
			.and_then(Value::as_array)
			.expect("flow surfaces")
			.iter()
			.filter_map(Value::as_str)
			.collect::<Vec<&str>>(),
		vec!["ExtHostRPC/ExtHostCommands"]
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9231)
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Strings(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9231/a"]
	);

	assert_eq!(
		Receipt.pointer("/variants/Renderer/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(Strings(&Receipt, "/variants/Renderer/flows"), vec!["ui/ok"]);

	assert_eq!(
		Strings(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/events").and_then(Value::as_str),
		Some(Digest_File(&EventsPath).as_str())
	);
}

/// Proves the cross-process receipt merges `Harness/CDP.json` rows and targets,
/// unions inspector ports from both event sources, and reports CDP flows and
/// the CDP events digest.
#[test]
fn CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Row = |Port:&str, Flow:&str, Pid:u64| {
		json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": Pid,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Items = vec![
		Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 10),
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
		Row("CDP/switch", "cdp/shared", 10),
	];

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"drained": [{
				"events": Items.clone(),
				"target": "ws://127.0.0.1:9231/a"
			}],
			"events": Items,
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write events metadata");

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
				"events": vec![
			Row("CDP/Runtime.evaluate", "cdp/shared", 20),
			Row("Shock/Drain", "cdp/2", 20),
		],
				"port": 9222,
				"targets": [
					"ws://127.0.0.1:9222/cdp",
					"ws://127.0.0.1:9231/a",
					"ws://127.0.0.1:58403/b"
				]
			}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(Count(&Receipt, "events"), Some(5));

	assert_eq!(Count(&Receipt, "flows"), Some(4));

	assert_eq!(Count(&Receipt, "pids"), Some(2));

	assert_eq!(Count(&Receipt, "crossProcessFlows"), Some(1));

	assert_eq!(Count(&Receipt, "cdp"), Some(3));

	assert_eq!(Count(&Receipt, "renderer"), Some(1));

	assert_eq!(Count(&Receipt, "rpc"), Some(1));

	assert_eq!(Count(&Receipt, "targets"), Some(3));

	assert_eq!(Strings(&Receipt, "/crossProcessFlows"), vec!["cdp/shared"]);

	assert_eq!(
		Strings(&Receipt, "/variants/CDP/flows"),
		vec!["cdp/2", "cdp/shared"]
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9231)
	);

	assert_eq!(
		Strings(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9222/cdp", "ws://127.0.0.1:9231/a"]
	);

	assert_eq!(Strings(&Receipt, "/variants/Renderer/flows"), vec!["ui/ok"]);

	assert_eq!(
		Strings(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(Digest_File(&CDP_Path).as_str())
	);

	assert_eq!(
		Receipt.pointer("/digests/events").and_then(Value::as_str),
		Some(Digest_File(&EventsPath).as_str())
	);
}

/// Proves the CDP variant falls back to the `Harness/CDP.json` port when the
/// events metadata carries no inspector port.
#[test]
fn CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Row = |Port:&str, Flow:&str, Pid:u64| {
		json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": Pid,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"events": [Row("Node/fs/readFileSync", "flow", 1)],
			"targets": ["ws://127.0.0.1:58403/b"]
		}),
	)
	.expect("write events metadata");

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
			"events": [Row("CDP/Runtime.evaluate", "cdp/1", 2)],
			"port": 9222,
			"targets": ["ws://127.0.0.1:9222/cdp"]
		}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9222)
	);

	assert_eq!(Strings(&Receipt, "/variants/CDP/flows"), vec!["cdp/1"]);

	assert_eq!(
		Strings(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9222/cdp"]
	);

	assert_eq!(
		Strings(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(Digest_File(&CDP_Path).as_str())
	);
}

/// Proves `Harness/CDP.json` rows already present in `Harness/Events.json`
/// are multiset-subtracted instead of double-counted, while novel CDP rows are
/// still appended.
#[test]
fn CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Row = |Port:&str, Flow:&str, Pid:u64| {
		json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": Pid,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Items = vec![
		Row("CDP/switch", "cdp/shared", 10),
		Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
		Row("Node/fs/readFileSync", "flow", 10),
	];

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"drained": [{
				"events": Items.clone(),
				"target": "ws://127.0.0.1:9231/a"
			}],
			"events": Items,
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write events metadata");

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
			"events": [
				Row("CDP/switch", "cdp/shared", 10),
				Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
				Row("CDP/Runtime.evaluate", "cdp/shared", 20)
			],
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(Count(&Receipt, "events"), Some(4));

	assert_eq!(Count(&Receipt, "flows"), Some(3));

	assert_eq!(Count(&Receipt, "cdp"), Some(2));

	assert_eq!(Count(&Receipt, "renderer"), Some(1));

	assert_eq!(Count(&Receipt, "inprocess"), Some(1));

	assert_eq!(Count(&Receipt, "rpc"), Some(0));

	assert_eq!(Strings(&Receipt, "/crossProcessFlows"), vec!["cdp/shared"]);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/variants/Renderer/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(Digest_File(&CDP_Path).as_str())
	);
}

/// Proves `Parity::UI::Generate` walks sorted extension packages, dedupes and
/// sorts scenarios by `Id`, counts kinds, and writes byte-identical `UI.json`
/// across runs.
#[test]
fn UI_Generate_Dedupes_Sorts_And_Writes_Deterministic_JSON() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("Repo");

	let WaterDir = Root.path().join("Water");

	std::fs::create_dir_all(Repo.join("extensions/alpha"))
		.expect("create alpha extension");

	std::fs::create_dir_all(Repo.join("extensions/beta"))
		.expect("create beta extension");

	std::fs::create_dir_all(Repo.join("extensions/empty"))
		.expect("create empty extension");

	JSON::Write::Fn(
		&Repo.join("extensions/beta/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "zeta.run", "title": "Zeta Run" },
					{ "command": "alpha.run", "title": "Beta Duplicate" }
				],
				"menus": {
					"view/title": [
						{ "command": "zeta.run", "when": "view == zeta" }
					]
				},
				"views": {
					"beta": [ { "id": "beta.view", "name": "Beta View" } ]
				}
			}
		}),
	)
	.expect("write beta package");

	JSON::Write::Fn(
		&Repo.join("extensions/alpha/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "alpha.run", "title": "Alpha Run" },
					{ "command": "alpha.run", "title": "Alpha Duplicate" },
					{ "command": "middle.run", "title": "Middle Run" }
				],
				"menus": {
					"editor/context": [
						{
							"command": "middle.run",
							"when": "resourceExtname == .ts"
						}
					]
				},
				"views": {
					"alpha": [ { "id": "alpha.view", "name": "Alpha View" } ]
				}
			}
		}),
	)
	.expect("write alpha package");

	let First =
		Parity::UI::Generate(&Repo, &WaterDir).expect("generate UI scenarios");

	assert_eq!(
		First,
		Parity::UI::Generate(&Repo, &WaterDir)
			.expect("regenerate UI scenarios"),
		"UI generation value is deterministic"
	);

	assert_eq!(
		std::fs::read(WaterDir.join("UI.json")).expect("read UI.json"),
		std::fs::read(WaterDir.join("UI.json")).expect("reread UI.json"),
		"UI.json bytes are deterministic"
	);

	assert_eq!(Count(&First, "commands"), Some(3));

	assert_eq!(Count(&First, "menus"), Some(2));

	assert_eq!(Count(&First, "views"), Some(2));

	assert_eq!(Count(&First, "scenarios"), Some(7));

	let Scenarios = First
		.get("scenarios")
		.and_then(Value::as_array)
		.expect("scenarios array");

	let IDs:Vec<&str> = Scenarios
		.iter()
		.map(|Item| Item.get("Id").and_then(Value::as_str).expect("id"))
		.collect();

	assert_eq!(
		IDs,
		vec![
			"command:alpha.run",
			"command:middle.run",
			"command:zeta.run",
			"menu:editor/context:middle.run",
			"menu:view/title:zeta.run",
			"view:alpha:alpha.view",
			"view:beta:beta.view",
		]
	);

	assert_eq!(
		Scenarios[0].get("Title").and_then(Value::as_str),
		Some("Alpha Run"),
		"alphabetically first package wins a duplicate Id"
	);

	let Source = First.get("source").and_then(Value::as_str).expect("source");

	assert!(
		Source.ends_with("extensions"),
		"source names the extensions directory: {Source}"
	);
}

/// Proves `Parity::UI::Generate` refuses a malformed extension package with a
/// path-prefixed error and writes no `UI.json`.
#[test]
fn UI_Generate_Refuses_Malformed_Package_JSON() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Repo = Root.path().join("Repo");

	let WaterDir = Root.path().join("Water");

	let Package = Repo.join("extensions/broken/package.json");

	std::fs::create_dir_all(Package.parent().expect("package parent"))
		.expect("create broken extension");

	std::fs::write(&Package, "{ not json").expect("write malformed package");

	let Error = Parity::UI::Generate(&Repo, &WaterDir)
		.expect_err("malformed package.json refused");

	assert!(
		Error.starts_with(&Package.display().to_string()),
		"error names the package path: {Error}"
	);

	assert!(
		!WaterDir.join("UI.json").exists(),
		"no UI.json is written on refusal"
	);
}

/// Proves the UI receipt prefers a generated `<WaterDir>/UI.json` over the
/// `Harness/Extension/package.json` fallback and reports coverage against it.
#[test]
fn UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	let Repo = Root.path().join("Repo");

	std::fs::create_dir_all(Repo.join("extensions/probe"))
		.expect("create probe extension");

	JSON::Write::Fn(
		&Repo.join("extensions/probe/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.alpha", "title": "Water Alpha" },
					{ "command": "water.beta", "title": "Water Beta" }
				]
			}
		}),
	)
	.expect("write probe package");

	Parity::UI::Generate(&Repo, &Dir).expect("generate UI scenarios");

	JSON::Write::Fn(
		&Dir.join("Harness/Extension/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.fallback", "title": "Water Fallback" }
				],
				"menus": {
					"view/title": [
						{ "command": "water.fallback", "when": "view == water" }
					]
				},
				"views": {
					"water": [ { "id": "water.view", "name": "Water View" } ]
				}
			}
		}),
	)
	.expect("write fallback package");

	Write_Events_Harness(
		&Dir,
		&[json!({
			"Args": "command:water.alpha",
			"ArgsBytes": 18,
			"DurationMS": 1,
			"Error": false,
			"Flow": "ui/ok",
			"PID": 42,
			"Port": "VSCodeAPI/commands/executeCommand",
			"Result": "ok",
			"ResultBytes": 2,
			"Stack": []
		})],
	);

	let _ = Parity::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/UI.json"))
		.expect("UI receipt parses");

	assert_eq!(Count(&Receipt, "scenarios"), Some(2));

	assert_eq!(Count(&Receipt, "steps"), Some(1));

	assert_eq!(Count(&Receipt, "observed"), Some(1));

	assert_eq!(Count(&Receipt, "missing"), Some(1));

	assert_eq!(Strings(&Receipt, "/observed"), vec!["command:water.alpha"]);

	assert_eq!(Strings(&Receipt, "/missing"), vec!["command:water.beta"]);

	assert_eq!(
		Receipt.get("source").and_then(Value::as_str),
		Some(Dir.join("UI.json").to_string_lossy().replace('\\', "/").as_str())
	);
}

/// Proves the UI receipt refuses a malformed generated `UI.json` with a
/// path-prefixed error.
#[test]
fn UI_Receipt_Refuses_Malformed_UI_JSON() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	std::fs::write(Dir.join("UI.json"), "{ not json")
		.expect("write malformed UI.json");

	Write_Events_Harness(
		&Dir,
		&[json!({
			"Args": "command:water.alpha",
			"ArgsBytes": 18,
			"DurationMS": 1,
			"Error": false,
			"Flow": "ui/ok",
			"PID": 42,
			"Port": "VSCodeAPI/commands/executeCommand",
			"Result": "ok",
			"ResultBytes": 2,
			"Stack": []
		})],
	);

	let Error = Parity::Fn(&Dir).expect_err("malformed UI.json refused");

	assert!(
		Error.starts_with(&Dir.join("UI.json").display().to_string()),
		"error names UI.json path: {Error}"
	);
}

#[test]
fn Normalizes_ExtHostRPC_Ports_Through_Coverage_Canonical_Port() {
	let Root = Fixture();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"ExtHostRPC/MainThreadCommandsShape",
				"ExtHostRPC/MainThreadLanguageModelToolsShape"
			]
		}),
	)
	.expect("write Dictionary.json");

	JSON::Write::Fn(
		&Dir.join("Protocol.json"),
		&json!({
			"proxyOrder": [
				"MainThreadAuthenticationShape",
				"MainThreadBulkEditsShape",
				"MainThreadLanguageModelsShape",
				"MainThreadEmbeddingsShape",
				"MainThreadChatAgentsShape2",
				"MainThreadChatAgentsShape",
				"MainThreadChatContextShape",
				"MainThreadChatDebugShape",
				"MainThreadCommandsShape"
			],
			"shapeMethods": {
				"MainThreadLanguageModelToolsShape": ["$getTools"]
			}
		}),
	)
	.expect("write Protocol.json");

	Write_Events_Harness(
		&Dir,
		&vec![
			Event("ExtHostRPC/9/$registerCommand", 4, 8, false),
			Event("ExtHostRPC/MainThreadChatSkills/$getTools", 4, 8, false),
			Event(
				"ExtHostRPC/MainThreadCommandsShape/$executeCommand",
				4,
				8,
				false,
			),
		],
	);

	let Value = Parity::Fn(&Dir).expect("parity");

	// Numeric id 9 maps through proxyOrder to MainThreadCommandsShape; the
	// MainThreadChatSkills context key maps to the single shape declaring
	// `$getTools`; the direct Shape port normalizes verbatim. The two schema
	// methods stay unexercised.
	assert_eq!(Count(&Value, "declared"), Some(4));

	assert_eq!(Count(&Value, "observed"), Some(2));

	assert_eq!(Count(&Value, "unexercised"), Some(2));

	assert_eq!(Count(&Value, "match"), Some(2));

	assert_eq!(Count(&Value, "mismatch"), Some(0));

	assert_eq!(
		Strings(&Value, "/match"),
		vec![
			"ExtHostRPC/MainThreadCommandsShape",
			"ExtHostRPC/MainThreadLanguageModelToolsShape"
		]
	);

	assert_eq!(
		Strings(&Value, "/unexercised"),
		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);
}

/// Proves the replay provider map overlays the authored
/// `Override/Water/Surfaces.rs` rows by `Surface` over the generated table,
/// while leaving non-overridden rows untouched and refusing malformed override
/// syntax.
#[test]
fn Surfaces_Of_Overlays_Authored_Overrides() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	Write_Surfaces(
		&Dir,
		&[("VSCodeAPI/one", "Passthrough"), ("VSCodeAPI/two", "Native")],
	);

	let OverridePath = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Override")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(OverridePath.parent().expect("override parent"))
		.expect("create override dir");

	let mut Text = Hosted::Text::Builder::New();

	Text.Line("pub const SURFACES: &[Row] = &[");

	Text.Line("	Row { Surface: \"VSCodeAPI/one\", Provider: \"Relay\" },");

	Text.Line("	Row { Surface: \"VSCodeAPI/three\", Provider: \"Discard\" },");

	Text.Line("];");

	std::fs::write(&OverridePath, Text.Finish())
		.expect("write override Surfaces.rs");

	let (Providers, _) =
		::Parity::Parity::Replay::Surfaces_Of(&Dir).expect("surfaces");

	assert_eq!(Providers.len(), 3);

	assert_eq!(
		Providers.get("VSCodeAPI/one").map(|Row| Row.Provider.as_str()),
		Some("Relay"),
		"authored override wins by surface"
	);

	assert_eq!(
		Providers.get("VSCodeAPI/two").map(|Row| Row.Provider.as_str()),
		Some("Native"),
		"non-overridden generated row is kept"
	);

	assert_eq!(
		Providers.get("VSCodeAPI/three").map(|Row| Row.Provider.as_str()),
		Some("Discard"),
		"authored-only override row is added"
	);

	std::fs::write(&OverridePath, "not rust {")
		.expect("write malformed override");

	let Error = ::Parity::Parity::Replay::Surfaces_Of(&Dir)
		.expect_err("malformed override must be refused");

	assert!(Error.contains("Surfaces.rs"), "unexpected error: {Error}");
}
