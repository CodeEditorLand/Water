//! # Parity::Test::Oracle::Oracle::Oracle_Writes_Deterministic_Metadata_Receipt: Oracle_Writes_Deterministic_Metadata_Receipt
//!
//! ## Contract
//!
//! - Leaf `Oracle::Oracle_Writes_Deterministic_Metadata_Receipt` of
//!   `Parity::Test::Oracle`; the parent router contract applies.

/// Proves the oracle writes deterministic metadata and receipt with the
/// explicit execution gap.
#[test]
fn Fn() {

	let (_Root, Editor, Water) = crate::Support::Fixture::Fn();

	let Value = Oracle::Fn::Fn(&Editor, &Water).expect("oracle");

	assert_eq!(crate::Support::Count::Fn(&Value, "scenarios"), Some(3));

	assert_eq!(crate::Support::Count::Fn(&Value, "suites"), Some(1));

	assert_eq!(crate::Support::Count::Fn(&Value, "tests"), Some(2));

	assert_eq!(crate::Support::Count::Fn(&Value, "skipped"), Some(1));

	assert_eq!(crate::Support::Count::Fn(&Value, "only"), Some(0));

	assert_eq!(crate::Support::Count::Fn(&Value, "files"), Some(1));

	assert_eq!(crate::Support::Count::Fn(&Value, "corroboration"), Some(4));

	assert_eq!(
		crate::Support::Count::Fn(&Value, "corroborationInteractive"),

		Some(1)
	);

	assert_eq!(crate::Support::Count::Fn(&Value, "corroborationMock"), Some(1));

	assert_eq!(crate::Support::Count::Fn(&Value, "corroborationSkip"), Some(2));

	assert_eq!(crate::Support::Count::Fn(&Value, "diagnostics"), Some(0));

	assert_eq!(
		crate::Support::Count::Fn(&Value, "diagnosticsPresent"),

		Some(0)
	);

	assert_eq!(crate::Support::Count::Fn(&Value, "diagnosticsRows"), Some(0));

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

		Some(crate::Support::SOURCE::Const.len() as u64)
	);

	assert_eq!(
		Sources[0].get("digest").and_then(Value::as_str),

		Some(
			Hosted::Digest::File::Fn(
				&Editor.join("src/vs/workbench/api/test/Sample.test.ts")
			)
			.expect("source digest")
			.as_str()
		)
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

	assert_eq!(
		JSON::Read::Fn(&Water.join("Oracle.json")).expect("Oracle.json"),

		Value
	);

	assert_eq!(
		JSON::Read::Fn(&Water.join("receipts/Oracle.json")).expect("receipt"),

		Value
	);

	let First = std::fs::read_to_string(Water.join("Oracle.json"))
		.expect("first Oracle.json");

	let First_Receipt =
		std::fs::read_to_string(Water.join("receipts/Oracle.json"))
			.expect("first receipt");

	let _ = Oracle::Fn::Fn(&Editor, &Water).expect("second oracle");

	assert_eq!(
		First,

		std::fs::read_to_string(Water.join("Oracle.json"))
			.expect("second Oracle.json")
	);

	assert_eq!(
		First_Receipt,

		std::fs::read_to_string(Water.join("receipts/Oracle.json"))
			.expect("second receipt")
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity::Oracle;

use Hosted::JSON;
