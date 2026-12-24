//! # Flow::Test::Flow::Selfcheck::Selfcheck_Fails_When_Policy_Is_Missing: Selfcheck_Fails_When_Policy_Is_Missing
//!
//! ## Contract
//!
//! - Leaf `Selfcheck::Selfcheck_Fails_When_Policy_Is_Missing` of `Flow::Test::Flow`; the parent router contract applies.

/// Proves a missing `Policy.json` fails only the `policy` check and still
/// writes `Selfcheck.json`.
#[test]
fn Fn() {
	let (_Root, _Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Selfcheck::Fn::Fn(&Dir).expect("selfcheck");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Policy = crate::Support::Check_Of::Fn(&Value, "policy");

	assert_eq!(Policy.get("ok").and_then(Value::as_bool), Some(false));

	assert!(
		Policy
			.get("detail")
			.and_then(Value::as_str)
			.unwrap_or("")
			.contains("Policy.json"),
		"policy detail must name Policy.json: {Policy}"
	);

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
		"receipts",
		"tests",
	] {
		assert_eq!(
			crate::Support::Check_Of::Fn(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} should pass"
		);
	}

	assert!(Dir.join("Selfcheck.json").is_file());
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
