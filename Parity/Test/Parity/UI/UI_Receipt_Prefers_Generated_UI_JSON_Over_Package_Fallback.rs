//! # Parity::Test::Parity::UI::UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback: UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Receipt_Prefers_Generated_UI_JSON_Over_Package_Fallback` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves the UI receipt prefers a generated `<WaterDir>/UI.json` over the
/// `Harness/Extension/package.json` fallback and reports coverage against it.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	let Repo = Root.path().join("Repo");

	std::fs::create_dir_all(Repo.join("extensions/probe"))
		.expect("create probe extension");

	JSON::Write::Fn(
		&Repo.join("extensions/probe/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.alpha", "title": "Water Alpha" },
					{ "command": "water.beta", "title": "Water Beta" }
				]
			}
		}),
	)
	.expect("write probe package");

	Parity::UI::Generate::Fn(&Repo, &Dir).expect("generate UI scenarios");

	JSON::Write::Fn(
		&Dir.join("Harness/Extension/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.fallback", "title": "Water Fallback" }
				],
				"menus": {
					"view/title": [
						{ "command": "water.fallback", "when": "view == water" }
					]
				},
				"views": {
					"water": [ { "id": "water.view", "name": "Water View" } ]
				}
			}
		}),
	)
	.expect("write fallback package");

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

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/UI.json"))
		.expect("UI receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "scenarios"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "steps"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "missing"), Some(1));

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/observed"), vec!["command:water.alpha"]);

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/missing"), vec!["command:water.beta"]);

	assert_eq!(
		Receipt.get("source").and_then(Value::as_str),
		Some(Dir.join("UI.json").to_string_lossy().replace('\\', "/").as_str())
	);
}
