//! # Flow::Test::Flow::Selfcheck::Selfcheck_Passes_When_Gates_And_Policy_Hold: Selfcheck_Passes_When_Gates_And_Policy_Hold
//!
//! ## Contract
//!
//! - Leaf `Selfcheck::Selfcheck_Passes_When_Gates_And_Policy_Hold` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves every selfcheck gate passes in order when the gates and
/// `Policy.json` hold, and `Selfcheck.json` matches the returned value.
#[test]
fn Fn() {
	let (_Root, _Editor, Dir) = crate::Support::Tree::Fn();

	let mut Skipped:Vec<Value> = crate::Support::Model::Fn()
		.Methods
		.iter()
		.map(|Method| {
			json!({
				"Skip": true,
				"Strategy": "Skip",
				"Surface": format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name)
			})
		})
		.collect();

	Skipped.push(json!({
		"Skip": true,
		"Strategy": "Skip",
		"Surface": "VSCodeAPI/tasks/fetchTasks"
	}));

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": Skipped }))
		.expect("write Policy.json");

	let Generated = Dir.join("Generated").join("Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	JSON::Write::Fn(
		&Generated.join("ILanguageFeaturesService.json"),
		&json!({
			"hoverProvider": "VSCodeAPI/languages/registerHoverProvider"
		}),
	)
	.expect("write Generated/Water map");

	let Value = Selfcheck::Fn::Fn(&Dir).expect("selfcheck");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(true));

	let Names:Vec<&str> = Value
		.get("checks")
		.and_then(Value::as_array)
		.expect("checks array")
		.iter()
		.map(|Item| Item.get("name").and_then(Value::as_str).expect("name"))
		.collect();

	assert_eq!(
		Names,
		vec![
			"coverage",
			"route",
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
			"tests"
		]
	);

	for Name in Names {
		let Check = crate::Support::Check_Of::Fn(&Value, Name);

		assert_eq!(
			Check.get("ok").and_then(Value::as_bool),
			Some(true),
			"check {Name} failed: {Check}"
		);

		assert!(
			Check.get("detail").and_then(Value::as_str).is_some(),
			"check {Name} missing detail"
		);
	}

	assert!(Dir.join("receipts/Parity.json").is_file());

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Selfcheck.json"))
			.expect("Selfcheck.json parses"),
		Value
	);
}
