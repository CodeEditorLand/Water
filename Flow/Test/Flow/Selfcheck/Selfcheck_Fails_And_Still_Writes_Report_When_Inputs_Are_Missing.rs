//! # Flow::Test::Flow::Selfcheck::Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing: Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing
//!
//! ## Contract
//!
//! - Leaf `Selfcheck::Selfcheck_Fails_And_Still_Writes_Report_When_Inputs_Are_Missing` of `Flow::Test::Flow`; the parent router contract applies.

/// Proves an empty directory fails every check, returns `ok: false` and still
/// writes `Selfcheck.json`; the bounded `tests` gate skips under the nested
/// test run and reports a passing detail.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Empty");

	std::fs::create_dir_all(&Dir).expect("create empty dir");

	let Value = Selfcheck::Fn::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	for Name in [
		"coverage",
		"route_state",
		"reverse",
		"reverse_determinism",
		"parity",
		"parity_determinism",
		"naming",
		"fixture_round_trip",
		"fixture_determinism",
		"policy",
		"receipts",
	] {
		assert_eq!(
			crate::Support::Check_Of::Fn(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(false),
			"check {Name} must fail on missing inputs"
		);
	}

	let Tests = crate::Support::Check_Of::Fn(&Value, "tests");

	assert_eq!(Tests.get("ok").and_then(Value::as_bool), Some(true));

	assert!(
		Tests
			.get("detail")
			.and_then(Value::as_str)
			.unwrap_or("")
			.contains("skipped"),
		"nested tests gate must report skipped: {Tests}"
	);

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Selfcheck.json"))
			.expect("Selfcheck.json parses"),
		Value
	);
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
