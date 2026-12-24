//! # Parity::Test::Parity::UI::UI_Receipt_Refuses_Malformed_UI_JSON: UI_Receipt_Refuses_Malformed_UI_JSON
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Receipt_Refuses_Malformed_UI_JSON` of `Parity::Test::Parity`; the parent router contract applies.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Proves the UI receipt refuses a malformed generated `UI.json` with a
/// path-prefixed error.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	std::fs::write(Dir.join("UI.json"), "{ not json")
		.expect("write malformed UI.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[json!({
			"Args": "command:water.alpha",
			"ArgsBytes": 18,
			"DurationMS": 1,
			"Error": false,
			"Flow": "ui/ok",
			"PID": 42,
			"Port": "VSCodeAPI/commands/executeCommand",
			"Result": "ok",
			"ResultBytes": 2,
			"Stack": []
		})],
	);

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("malformed UI.json refused");

	assert!(
		Error.starts_with(&Dir.join("UI.json").display().to_string()),
		"error names UI.json path: {Error}"
	);
}
