//! # Flow::Test::Flow::Selfcheck::Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented: Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented
//!
//! ## Contract
//!
//! - Leaf `Selfcheck::Selfcheck_Fails_Naming_When_Emitted_Identifier_Is_Invented` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves an emitted identifier absent from the schema/dictionary fails only
/// the `naming` check while the rest of the sweep still reports.
#[test]
fn Fn() {
	let (_Root, _Editor, Dir) = crate::Support::Tree::Fn();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": [] }))
		.expect("write Policy.json");

	let Generated = Dir.join("Generated").join("Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	JSON::Write::Fn(
		&Generated.join("ILanguageFeaturesService.json"),
		&json!({
			"inventedProvider": "VSCodeAPI/languages/registerInventedProvider"
		}),
	)
	.expect("write invented Generated/Water map");

	let Value = Selfcheck::Fn::Fn(&Dir).expect("selfcheck writes report");

	assert_eq!(Value.get("ok").and_then(Value::as_bool), Some(false));

	let Naming = crate::Support::Check_Of::Fn(&Value, "naming");

	assert_eq!(Naming.get("ok").and_then(Value::as_bool), Some(false));

	let Detail =
		Naming.get("detail").and_then(Value::as_str).expect("naming detail");

	assert!(Detail.contains("Naming gate refused"), "{Detail}");

	assert!(Detail.contains("inventedProvider"), "{Detail}");

	for Name in [
		"coverage",
		"route_state",
		"reverse",
		"reverse_determinism",
		"parity",
		"parity_determinism",
		"fixture_round_trip",
		"fixture_determinism",
		"policy",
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
