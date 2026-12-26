//! # Flow::Test::Corroboration::Sources::Derives_Oracle_Source_From_Normalized_Test_Stem: Derives_Oracle_Source_From_Normalized_Test_Stem
//!
//! ## Contract
//!
//! - Leaf `Sources::Derives_Oracle_Source_From_Normalized_Test_Stem` of
//!   `Flow::Test::Corroboration`; the parent router contract applies.

/// Proves oracle derivation maps a normalized suite/test-file stem to a
/// normalized surface leaf (case-insensitive, `Shape` removed).
#[test]
fn Fn() {

	let (_Temp, Dir) = crate::Support::Fixture::Fn();

	let Coverage_Path = Dir.join("Coverage.json");

	let mut Coverage = JSON::Read::Fn(&Coverage_Path).expect("coverage");

	Coverage["route"]["declared"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/ExtHostCommentsShape",
	]);

	Coverage["route"]["observed"] = json!([
		"VSCodeAPI/noPolicy",

		"VSCodeAPI/observed",

		"ExtHostRPC/ExtHostCommentsShape",
	]);

	JSON::Write::Fn(&Coverage_Path, &Coverage).expect("write coverage");

	let Policy_Path = Dir.join("Policy.json");

	let mut Policy = JSON::Read::Fn(&Policy_Path).expect("policy");

	Policy["surfaces"].as_array_mut().expect("surfaces").push(json!({
		"Effect": "Read",
		"Reason": "oracle agrees",
		"Skip": false,
		"Strategy": "Fuzz",
		"Surface": "ExtHostRPC/ExtHostCommentsShape",
	}));

	JSON::Write::Fn(&Policy_Path, &Policy).expect("write policy");

	crate::Support::Write::Fn(
		&Dir,

		"OracleExecution.json",

		&json!({
			"cases": [
				{
					"file": "src/vs/workbench/api/test/common/extHostComments.test.ts",
					"status": "passed",
					"suite": "ExtHostComments",
					"test": "example",
				},
			],
		}),
	);

	let Value = Corroboration::Fn::Fn(&Dir).expect("corroboration");

	let Rows = Value.as_array().expect("array");

	let Row = Rows
		.iter()
		.find(|Item| {
			Item["Surface"] == json!("ExtHostRPC/ExtHostCommentsShape")
		})
		.expect("oracle row");

	assert_eq!(Row["Sources"], json!(["OracleExecution.json", "Policy.json"]));

	assert_eq!(Row["Independent"], json!(true));

	assert_eq!(Row["Agree"], json!(true));

	assert_eq!(Row["Witness"], json!("oracle agrees"));
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::{Corroboration, RouteState};
