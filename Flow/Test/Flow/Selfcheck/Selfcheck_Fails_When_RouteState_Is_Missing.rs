//! # Flow::Test::Flow::Selfcheck::Selfcheck_Fails_When_RouteState_Is_Missing: Selfcheck_Fails_When_RouteState_Is_Missing
//!
//! ## Contract
//!
//! - Leaf `Selfcheck::Selfcheck_Fails_When_RouteState_Is_Missing` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves a missing `RouteState.json` fails the `route_state` check while the
/// rest of the sweep still reports and writes `Selfcheck.json`.
#[test]
fn Fn() {
	let (_Root, _Editor, Dir) = crate::Support::Tree::Fn();

	std::fs::remove_file(Dir.join("RouteState.json"))
		.expect("remove RouteState.json");

	let Value = Selfcheck::Fn::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Route_State = crate::Support::Check_Of::Fn(&Value, "route_state");

	assert_eq!(Route_State.get("ok").and_then(Value::as_bool), Some(false));

	let Detail = Route_State
		.get("detail")
		.and_then(Value::as_str)
		.expect("route_state detail");

	assert!(Detail.contains("RouteState"), "{Detail}");

	for Name in ["coverage", "route", "reverse", "parity", "tests"] {
		assert_eq!(
			crate::Support::Check_Of::Fn(&Value, Name).get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} should pass"
		);
	}

	assert!(Dir.join("Selfcheck.json").is_file());
}
