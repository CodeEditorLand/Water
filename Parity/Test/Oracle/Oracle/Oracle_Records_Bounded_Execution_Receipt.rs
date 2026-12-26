//! # Parity::Test::Oracle::Oracle::Oracle_Records_Bounded_Execution_Receipt: Oracle_Records_Bounded_Execution_Receipt
//!
//! ## Contract
//!
//! - Leaf `Oracle::Oracle_Records_Bounded_Execution_Receipt` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves a supplied `OracleExecution.json` is summarized, digested and turns
/// the gap into a bounded execution gap while keeping `fullSuite:false`.
#[test]
fn Fn() {

	let (_Root, Editor, Water) = crate::Support::Fixture::Fn();

	JSON::Write::Fn(
		&Water.join("OracleExecution.json"),

		&json!({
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
		}),
	)
	.expect("write execution receipt");

	let Execution_Digest =
		Hosted::Digest::File::Fn(&Water.join("OracleExecution.json"))
			.expect("execution digest");

	let Value = Oracle::Fn::Fn(&Editor, &Water).expect("oracle");

	assert_eq!(crate::Support::Count::Fn(&Value, "executedFiles"), Some(2));

	assert_eq!(crate::Support::Count::Fn(&Value, "executedSuites"), Some(2));

	assert_eq!(crate::Support::Count::Fn(&Value, "executedTests"), Some(3));

	assert_eq!(crate::Support::Count::Fn(&Value, "executedPassed"), Some(2));

	assert_eq!(crate::Support::Count::Fn(&Value, "executedFailed"), Some(0));

	assert_eq!(crate::Support::Count::Fn(&Value, "executedSkipped"), Some(1));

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

	assert_eq!(
		Value
			.get("digests")
			.expect("digests object")
			.get("execution")
			.and_then(Value::as_str),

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

	assert_eq!(
		JSON::Read::Fn(&Water.join("receipts/Oracle.json")).expect("receipt"),

		Value
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
