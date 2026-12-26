//! # Parity::Test::Oracle::Oracle::Oracle_Refuses_Malformed_Execution_Receipt: Oracle_Refuses_Malformed_Execution_Receipt
//!
//! ## Contract
//!
//! - Leaf `Oracle::Oracle_Refuses_Malformed_Execution_Receipt` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves malformed, incomplete and count-inconsistent execution receipts
/// refuse before any output is written.
#[test]
fn Fn() {

	let (_Root, Editor, Water) = crate::Support::Fixture::Fn();

	let Path = Water.join("OracleExecution.json");

	std::fs::write(&Path, "{ not json").expect("write malformed execution");

	let Error =
		Oracle::Fn::Fn(&Editor, &Water).expect_err("bad execution JSON");

	assert!(
		Error.contains("OracleExecution.json"),

		"unexpected error: {Error}"
	);

	std::fs::write(&Path, json!({ "runner": "mocha" }).to_string())
		.expect("write incomplete execution");

	let Error =
		Oracle::Fn::Fn(&Editor, &Water).expect_err("incomplete execution");

	assert!(
		Error.contains("OracleExecution.json"),

		"unexpected error: {Error}"
	);

	assert!(Error.contains("status"), "unexpected error: {Error}");

	JSON::Write::Fn(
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
		Oracle::Fn::Fn(&Editor, &Water).expect_err("inconsistent execution");

	assert!(Error.contains("must equal tests"), "unexpected error: {Error}");

	assert!(
		!Water.join("Oracle.json").exists(),

		"refused run must not write Oracle.json"
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
