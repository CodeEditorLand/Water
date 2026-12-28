//! # Parity::Test::Oracle::Oracle::Oracle_Accepts_Complete_Full_Suite_Receipt: Oracle_Accepts_Complete_Full_Suite_Receipt
//!
//! ## Contract
//!
//! - Leaf `Oracle::Oracle_Accepts_Complete_Full_Suite_Receipt` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves a `status:full` receipt covering every parsed file, suite and test
/// with zero failures turns the gap into `fullSuite:true` / `bounded:false`.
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
		}),
	)
	.expect("write complete full receipt");

	let Value = Oracle::Fn::Fn(&Editor, &Water).expect("oracle");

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

	assert_eq!(
		Value
			.get("policy")
			.expect("policy object")
			.pointer("/fullSuite/supported")
			.and_then(Value::as_bool),

		Some(false)
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
