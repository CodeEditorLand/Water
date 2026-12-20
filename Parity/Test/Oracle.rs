//! # Parity::Test::Oracle: bounded VS Code test-suite oracle contract
//!
//! ## Contract
//!
//! - `Oracle_Writes_Deterministic_Metadata_Receipt` proves counts, sources,
//!   scenarios, corroboration, absent diagnostics, optional digests, the
//!   bounded `policy` contract, the explicit `gap.feasible:false` and
//!   byte-identical `Oracle.json` / `receipts/Oracle.json` across runs.
//! - `Oracle_Summarizes_Diagnostics_And_Optional_Digests` proves the bounded
//!   64-row diagnostics summary, present digests and optional input digests
//!   including `Parity.json`.
//! - `Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics` proves the
//!   refusal boundary.
//! - `Oracle_Records_Bounded_Execution_Receipt` proves an optional
//!   `OracleExecution.json` becomes the `execution` summary,
//!   `counts.executed*`, `digests.execution` and the bounded `gap`
//!   (`feasible:true`, `bounded:true`, `fullSuite:false`).
//! - `Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete` proves a
//!   `status:full` receipt that does not cover all parsed files/suites/tests
//!   cannot claim `gap.fullSuite:true`.
//! - `Oracle_Accepts_Complete_Full_Suite_Receipt` proves a `status:full`
//!   receipt covering every parsed file/suite/test with zero failures turns the
//!   gap into `fullSuite:true` / `bounded:false`.
//! - `Oracle_Refuses_Malformed_Execution_Receipt` proves malformed or
//!   count-inconsistent execution receipts refuse without writing outputs.
//!
//! ## Limits
//!
//! - Synthetic Editor fixture only; the real Editor is exercised by the `Water
//!   Oracle` verb, not this test.
//! - The oracle never executes the VS Code mocha suite itself; it only reads a
//!   bounded-run receipt written by an external runner.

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

use serde_json::{Value, json};
use tempfile::TempDir;
use ::Parity::Parity::Oracle;
use Hosted::JSON;

/// Test file content with one suite, two tests, one skipped test, an
/// interactive call, a mock and `.skip()` calls.
const SOURCE:&str = "\
suite('Alpha', () => {
	test('one', () => {
		vscode.window.showInformationMessage('hi');
		mock('thing');
		runner.skip();
	});
	test.skip('two', () => {});
});
";

/// Builds a temporary Editor with one API test file and an empty Water
/// directory.
fn Fixture() -> (TempDir, PathBuf, PathBuf) {
	let Root = tempfile::tempdir().expect("temp dir");

	let Editor = Root.path().join("Editor");

	let Test = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("test");

	std::fs::create_dir_all(&Test).expect("create test root");

	std::fs::write(Test.join("Sample.test.ts"), SOURCE)
		.expect("write test file");

	let Water = Root.path().join("Water");

	std::fs::create_dir_all(&Water).expect("create water dir");

	(Root, Editor, Water)
}

/// Reads `/counts/<Name>` as a `u64`.
fn Count(Value:&Value, Name:&str) -> Option<u64> {
	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}

/// Proves the oracle writes deterministic metadata and receipt with the
/// explicit execution gap.
#[test]
fn Oracle_Writes_Deterministic_Metadata_Receipt() {
	let (_Root, Editor, Water) = Fixture();

	let Value = Oracle::Fn(&Editor, &Water).expect("oracle");

	assert_eq!(Count(&Value, "scenarios"), Some(3));

	assert_eq!(Count(&Value, "suites"), Some(1));

	assert_eq!(Count(&Value, "tests"), Some(2));

	assert_eq!(Count(&Value, "skipped"), Some(1));

	assert_eq!(Count(&Value, "only"), Some(0));

	assert_eq!(Count(&Value, "files"), Some(1));

	assert_eq!(Count(&Value, "corroboration"), Some(4));

	assert_eq!(Count(&Value, "corroborationInteractive"), Some(1));

	assert_eq!(Count(&Value, "corroborationMock"), Some(1));

	assert_eq!(Count(&Value, "corroborationSkip"), Some(2));

	assert_eq!(Count(&Value, "diagnostics"), Some(0));

	assert_eq!(Count(&Value, "diagnosticsPresent"), Some(0));

	assert_eq!(Count(&Value, "diagnosticsRows"), Some(0));

	let Gap = Value.get("gap").expect("gap object");

	assert_eq!(Gap.get("feasible").and_then(Value::as_bool), Some(false));

	assert_eq!(Gap.get("runner").and_then(Value::as_str), Some("not run"));

	for Key in ["execution", "reason"] {
		assert!(
			Gap.get(Key)
				.and_then(Value::as_str)
				.is_some_and(|Text| !Text.is_empty()),
			"gap {Key} must be non-empty"
		);
	}

	let Scenarios =
		Value.get("scenarios").and_then(Value::as_array).expect("scenarios");

	assert_eq!(Scenarios.len(), 3);

	assert_eq!(Scenarios[0].get("kind").and_then(Value::as_str), Some("suite"));

	assert_eq!(Scenarios[0].get("name").and_then(Value::as_str), Some("Alpha"));

	assert_eq!(
		Scenarios[0].get("file").and_then(Value::as_str),
		Some("src/vs/workbench/api/test/Sample.test.ts")
	);

	assert_eq!(Scenarios[2].get("skip").and_then(Value::as_bool), Some(true));

	let Sources =
		Value.get("sources").and_then(Value::as_array).expect("sources");

	assert_eq!(Sources.len(), 1);

	assert_eq!(
		Sources[0].get("bytes").and_then(Value::as_u64),
		Some(SOURCE.len() as u64)
	);

	let TestFile = Editor.join("src/vs/workbench/api/test/Sample.test.ts");

	assert_eq!(
		Sources[0].get("digest").and_then(Value::as_str),
		Some(Hosted::Digest::File(&TestFile).expect("source digest").as_str())
	);

	assert_eq!(Sources[0].get("skipped").and_then(Value::as_u64), Some(1));

	assert_eq!(Sources[0].get("suites").and_then(Value::as_u64), Some(1));

	assert_eq!(Sources[0].get("tests").and_then(Value::as_u64), Some(2));

	let Diagnostics = Value.get("diagnostics").expect("diagnostics object");

	assert_eq!(
		Diagnostics.get("present").and_then(Value::as_bool),
		Some(false)
	);

	assert!(Diagnostics.get("digest").is_some_and(Value::is_null));

	let Digests = Value.get("digests").expect("digests object");

	for Key in ["diagnostics", "events", "parity", "policy"] {
		assert!(
			Digests.get(Key).is_some_and(Value::is_null),
			"digest {Key} must be null"
		);
	}

	let Policy = Value.get("policy").expect("policy object");

	assert_eq!(
		Policy.get("mode").and_then(Value::as_str),
		Some("bounded-mocha-subset")
	);

	assert_eq!(Policy.get("supported").and_then(Value::as_bool), Some(true));

	let Subset = Policy.get("subset").expect("policy subset");

	assert_eq!(
		Subset.get("scope").and_then(Value::as_str),
		Some("src/vs/workbench/api/test/common/**")
	);

	assert_eq!(
		Subset.get("execution").and_then(Value::as_str),
		Some("OracleExecution.json")
	);

	let Full = Policy.get("fullSuite").expect("policy fullSuite");

	assert_eq!(Full.get("supported").and_then(Value::as_bool), Some(false));

	assert!(
		Full.get("command")
			.and_then(Value::as_str)
			.is_some_and(|Text| Text.contains("scripts/test.sh")),
		"fullSuite command must name the Editor harness"
	);

	for Key in ["prerequisites", "acceptance"] {
		assert!(
			Full.get(Key)
				.and_then(Value::as_array)
				.is_some_and(|Items| !Items.is_empty()),
			"fullSuite {Key} must be a non-empty list"
		);
	}

	let Written = JSON::Read(&Water.join("Oracle.json")).expect("Oracle.json");

	let Receipt =
		JSON::Read(&Water.join("receipts/Oracle.json")).expect("receipt");

	assert_eq!(Written, Value);

	assert_eq!(Receipt, Value);

	let First = std::fs::read_to_string(Water.join("Oracle.json"))
		.expect("first Oracle.json");

	let First_Receipt =
		std::fs::read_to_string(Water.join("receipts/Oracle.json"))
			.expect("first receipt");

	let _ = Oracle::Fn(&Editor, &Water).expect("second oracle");

	let Second = std::fs::read_to_string(Water.join("Oracle.json"))
		.expect("second Oracle.json");

	let Second_Receipt =
		std::fs::read_to_string(Water.join("receipts/Oracle.json"))
			.expect("second receipt");

	assert_eq!(First, Second);

	assert_eq!(First_Receipt, Second_Receipt);
}

/// Proves diagnostics are summarized to 64 rows and present input digests are
/// recorded.
#[test]
fn Oracle_Summarizes_Diagnostics_And_Optional_Digests() {
	let (_Root, Editor, Water) = Fixture();

	let Rows:Vec<Value> = (0..70)
		.map(|Index| {
			json!({
				"category": "error",
				"code": Index,
				"col": 1,
				"file": "Main.ts",
				"line": 1,
				"message": format!("message {Index}"),
				"source": "ts"
			})
		})
		.collect();

	JSON::Write(
		&Water.join("diagnostics.json"),
		&json!({
			"count": 70,
			"diagnostics": Rows,
			"dir": "/tmp",
			"ok": false,
			"status": "DiagnosticsPresent",
			"tsconfig": "/tmp/tsconfig.json"
		}),
	)
	.expect("write diagnostics");

	JSON::Write(&Water.join("Policy.json"), &json!({ "surfaces": [] }))
		.expect("write Policy.json");

	JSON::Write(&Water.join("Parity.json"), &json!({ "status": "Not_Proven" }))
		.expect("write Parity.json");

	let Events = Water.join("Harness").join("Events.json");

	JSON::Write(&Events, &json!({ "events": [] })).expect("write Events.json");

	let Value = Oracle::Fn(&Editor, &Water).expect("oracle");

	assert_eq!(Count(&Value, "diagnostics"), Some(70));

	assert_eq!(Count(&Value, "diagnosticsPresent"), Some(1));

	assert_eq!(Count(&Value, "diagnosticsRows"), Some(70));

	let Diagnostics = Value.get("diagnostics").expect("diagnostics object");

	assert_eq!(Diagnostics.get("present").and_then(Value::as_bool), Some(true));

	assert_eq!(Diagnostics.get("rowsTotal").and_then(Value::as_u64), Some(70));

	assert_eq!(
		Diagnostics.get("truncated").and_then(Value::as_bool),
		Some(true)
	);

	assert_eq!(
		Diagnostics.get("rows").and_then(Value::as_array).map(Vec::len),
		Some(64)
	);

	let Diagnostics_Digest =
		Hosted::Digest::File(&Water.join("diagnostics.json"))
			.expect("diag digest");

	assert_eq!(
		Diagnostics.get("digest").and_then(Value::as_str),
		Some(Diagnostics_Digest.as_str())
	);

	let Digests = Value.get("digests").expect("digests object");

	assert_eq!(
		Digests.get("diagnostics").and_then(Value::as_str),
		Some(Diagnostics_Digest.as_str())
	);

	assert_eq!(
		Digests.get("policy").and_then(Value::as_str),
		Some(
			Hosted::Digest::File(&Water.join("Policy.json"))
				.expect("policy digest")
				.as_str()
		)
	);

	assert_eq!(
		Digests.get("events").and_then(Value::as_str),
		Some(Hosted::Digest::File(&Events).expect("events digest").as_str())
	);

	assert_eq!(
		Digests.get("parity").and_then(Value::as_str),
		Some(
			Hosted::Digest::File(&Water.join("Parity.json"))
				.expect("parity digest")
				.as_str()
		)
	);

	let Receipt =
		JSON::Read(&Water.join("receipts/Oracle.json")).expect("receipt");

	assert_eq!(Receipt, Value);
}

/// Proves a missing Editor and malformed diagnostics refuse.
#[test]
fn Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics() {
	let (_Root, Editor, Water) = Fixture();

	let Missing = Editor.join("NoSuchEditor");

	let Error = Oracle::Fn(&Missing, &Water).expect_err("missing editor");

	assert!(Error.contains("Editor_Missing"), "unexpected error: {Error}");

	std::fs::write(Water.join("diagnostics.json"), "{ not json")
		.expect("write malformed diagnostics");

	let Error = Oracle::Fn(&Editor, &Water).expect_err("bad diagnostics");

	assert!(Error.contains("diagnostics.json"), "unexpected error: {Error}");

	let _ = Path::new(&Error);
}

/// Proves a supplied `OracleExecution.json` is summarized, digested and turns
/// the gap into a bounded execution gap while keeping `fullSuite:false`.
#[test]
fn Oracle_Records_Bounded_Execution_Receipt() {
	let (_Root, Editor, Water) = Fixture();

	let Receipt = json!({
		"cases": [
			{
				"file": "src/vs/workbench/api/test/Sample.test.ts",
				"status": "passed",
				"suite": "Alpha",
				"test": "one"
			},
			{
				"file": "src/vs/workbench/api/test/Sample.test.ts",
				"status": "skipped",
				"suite": "Alpha",
				"test": "two"
			},
			{
				"file": "src/vs/workbench/api/test/Other.test.ts",
				"status": "passed",
				"suite": "Beta",
				"test": "three"
			}
		],
		"failed": 0,
		"files": 2,
		"passed": 2,
		"runner": "mocha 12.0.3 / Node v24.22.3",
		"skipped": 1,
		"status": "bounded",
		"suites": 2,
		"tests": 3
	});

	JSON::Write(&Water.join("OracleExecution.json"), &Receipt)
		.expect("write execution receipt");

	let Execution_Digest =
		Hosted::Digest::File(&Water.join("OracleExecution.json"))
			.expect("execution digest");

	let Value = Oracle::Fn(&Editor, &Water).expect("oracle");

	assert_eq!(Count(&Value, "executedFiles"), Some(2));

	assert_eq!(Count(&Value, "executedSuites"), Some(2));

	assert_eq!(Count(&Value, "executedTests"), Some(3));

	assert_eq!(Count(&Value, "executedPassed"), Some(2));

	assert_eq!(Count(&Value, "executedFailed"), Some(0));

	assert_eq!(Count(&Value, "executedSkipped"), Some(1));

	let Execution = Value.get("execution").expect("execution object");

	assert_eq!(Execution.get("present").and_then(Value::as_bool), Some(true));

	assert_eq!(
		Execution.get("runner").and_then(Value::as_str),

		Some("mocha 12.0.3 / Node v24.22.3")
	);

	assert_eq!(
		Execution.get("status").and_then(Value::as_str),

		Some("bounded")
	);

	assert_eq!(
		Execution.get("digest").and_then(Value::as_str),

		Some(Execution_Digest.as_str())
	);

	assert_eq!(Execution.get("casesTotal").and_then(Value::as_u64), Some(3));

	assert_eq!(
		Execution.get("truncated").and_then(Value::as_bool),

		Some(false)
	);

	let Cases =
		Execution.get("cases").and_then(Value::as_array).expect("cases");

	assert_eq!(Cases.len(), 3);

	let Files:Vec<&str> = Cases
		.iter()
		.filter_map(|Case| Case.get("file").and_then(Value::as_str))
		.collect();

	assert_eq!(
		Files,

		vec![
			"src/vs/workbench/api/test/Other.test.ts",

			"src/vs/workbench/api/test/Sample.test.ts",

			"src/vs/workbench/api/test/Sample.test.ts"
		]
	);

	let Digests = Value.get("digests").expect("digests object");

	assert_eq!(
		Digests.get("execution").and_then(Value::as_str),

		Some(Execution_Digest.as_str())
	);

	let Gap = Value.get("gap").expect("gap object");

	assert_eq!(Gap.get("feasible").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("bounded").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("fullSuite").and_then(Value::as_bool), Some(false));

	assert_eq!(
		Gap.get("runner").and_then(Value::as_str),

		Some("mocha 12.0.3 / Node v24.22.3")
	);

	assert_eq!(Gap.get("status").and_then(Value::as_str), Some("bounded"));

	let Execution_Text = Gap
		.get("execution")
		.and_then(Value::as_str)
		.expect("gap execution text");

	assert!(
		Execution_Text
			.contains("bounded subset executed: 2 files / 2 suites / 3 tests"),

		"unexpected gap execution: {Execution_Text}"
	);

	assert!(
		Gap.get("reason")
			.and_then(Value::as_str)
			.is_some_and(|Text| Text.contains("full VS Code test-suite")),

		"gap reason must keep the full-suite limitation"
	);

	let Receipt_Value =
		JSON::Read(&Water.join("receipts/Oracle.json")).expect("receipt");

	assert_eq!(Receipt_Value, Value);
}

/// Proves a `status:full` receipt that does not cover every parsed file, suite
/// and test cannot claim `gap.fullSuite:true`.
#[test]
fn Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete() {

	let (_Root, Editor, Water) = Fixture();

	let Receipt = json!({
		"cases": [
			{
				"file": "src/vs/workbench/api/test/Sample.test.ts",
				"status": "passed",
				"suite": "Alpha",
				"test": "one"
			}
		],
		"failed": 0,
		"files": 1,
		"passed": 1,
		"runner": "mocha 12.0.3 / Node v24.22.3",
		"skipped": 0,
		"status": "full",
		"suites": 1,
		"tests": 1
	});

	JSON::Write(&Water.join("OracleExecution.json"), &Receipt)
		.expect("write incomplete full receipt");

	let Value = Oracle::Fn(&Editor, &Water).expect("oracle");

	let Gap = Value.get("gap").expect("gap object");

	assert_eq!(Gap.get("feasible").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("bounded").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("fullSuite").and_then(Value::as_bool), Some(false));

	assert_eq!(Gap.get("status").and_then(Value::as_str), Some("full"));

	assert!(
		Gap.get("reason")
			.and_then(Value::as_str)
			.is_some_and(|Text| Text.contains("treated as a bounded subset")),

		"incomplete full claim must stay bounded"
	);
}

/// Proves a `status:full` receipt covering every parsed file, suite and test
/// with zero failures turns the gap into `fullSuite:true` / `bounded:false`.
#[test]
fn Oracle_Accepts_Complete_Full_Suite_Receipt() {

	let (_Root, Editor, Water) = Fixture();

	let Receipt = json!({
		"cases": [
			{
				"file": "src/vs/workbench/api/test/Sample.test.ts",
				"status": "passed",
				"suite": "Alpha",
				"test": "one"
			},
			{
				"file": "src/vs/workbench/api/test/Sample.test.ts",
				"status": "skipped",
				"suite": "Alpha",
				"test": "two"
			}
		],
		"failed": 0,
		"files": 1,
		"passed": 1,
		"runner": "mocha 12.0.3 / Node v24.22.3",
		"skipped": 1,
		"status": "full",
		"suites": 1,
		"tests": 2
	});

	JSON::Write(&Water.join("OracleExecution.json"), &Receipt)
		.expect("write complete full receipt");

	let Value = Oracle::Fn(&Editor, &Water).expect("oracle");

	let Gap = Value.get("gap").expect("gap object");

	assert_eq!(Gap.get("feasible").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("bounded").and_then(Value::as_bool), Some(false));

	assert_eq!(Gap.get("fullSuite").and_then(Value::as_bool), Some(true));

	assert_eq!(Gap.get("status").and_then(Value::as_str), Some("full"));

	assert!(
		Gap.get("execution").and_then(Value::as_str).is_some_and(|Text| {
			Text.contains("full suite executed: 1 files / 1 suites / 2 tests")
		}),

		"complete full receipt must be reported as full"
	);

	let Policy = Value.get("policy").expect("policy object");

	assert_eq!(
		Policy.pointer("/fullSuite/supported").and_then(Value::as_bool),

		Some(false)
	);
}

/// Proves malformed, incomplete and count-inconsistent execution receipts
/// refuse before any output is written.
#[test]
fn Oracle_Refuses_Malformed_Execution_Receipt() {

	let (_Root, Editor, Water) = Fixture();

	let Path = Water.join("OracleExecution.json");

	std::fs::write(&Path, "{ not json").expect("write malformed execution");

	let Error = Oracle::Fn(&Editor, &Water).expect_err("bad execution JSON");

	assert!(
		Error.contains("OracleExecution.json"),

		"unexpected error: {Error}"
	);

	std::fs::write(&Path, json!({ "runner": "mocha" }).to_string())
		.expect("write incomplete execution");

	let Error = Oracle::Fn(&Editor, &Water).expect_err("incomplete execution");

	assert!(
		Error.contains("OracleExecution.json"),

		"unexpected error: {Error}"
	);

	assert!(Error.contains("status"), "unexpected error: {Error}");

	JSON::Write(
		&Path,

		&json!({
			"cases": [],
			"failed": 0,
			"files": 1,
			"passed": 1,
			"runner": "mocha",
			"skipped": 0,
			"status": "bounded",
			"suites": 1,
			"tests": 2
		}),
	)
	.expect("write inconsistent execution");

	let Error =
		Oracle::Fn(&Editor, &Water).expect_err("inconsistent execution");

	assert!(Error.contains("must equal tests"), "unexpected error: {Error}");

	assert!(
		!Water.join("Oracle.json").exists(),

		"refused run must not write Oracle.json"
	);
}
