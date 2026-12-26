//! # Parity::Test::Oracle::Oracle::Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete: Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete
//!
//! ## Contract
//!
//! - Leaf `Oracle::Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves a `status:full` receipt that does not cover every parsed file, suite
/// and test cannot claim `gap.fullSuite:true`.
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
		}),
	)
	.expect("write incomplete full receipt");

	let Value = Oracle::Fn::Fn(&Editor, &Water).expect("oracle");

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

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
