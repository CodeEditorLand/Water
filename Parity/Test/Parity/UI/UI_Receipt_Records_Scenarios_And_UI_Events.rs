//! # Parity::Test::Parity::UI::UI_Receipt_Records_Scenarios_And_UI_Events: UI_Receipt_Records_Scenarios_And_UI_Events
//!
//! ## Contract
//!
//! - Leaf `UI::UI_Receipt_Records_Scenarios_And_UI_Events` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves the UI receipt derives scenarios from the water-probe package
/// contributions and records `ui/ok` / `ui/fail` steps, flows, PIDs, failures
/// and scenario coverage.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Harness/Extension/package.json"),
		&json!({
			"contributes": {
				"commands": [
					{ "command": "water.hello", "title": "Water Hello" }
				],
				"menus": {
					"view/title": [
						{ "command": "water.hello", "when": "view == water" }
					]
				},
				"views": {
					"water": [
						{ "id": "water.view", "name": "Water View" }
					]
				}
			}
		}),
	)
	.expect("write water-probe package.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[
			json!({
				"Args": "command:water.hello",
				"ArgsBytes": 18,
				"DurationMS": 1,
				"Error": false,
				"Flow": "ui/ok",
				"PID": 42,
				"Port": "VSCodeAPI/commands/executeCommand",
				"Result": "ok",
				"ResultBytes": 2,
				"Stack": []
			}),
			json!({
				"Args": "view:water:water.view",
				"ArgsBytes": 21,
				"DurationMS": 1,
				"Error": true,
				"Flow": "ui/fail",
				"PID": 42,
				"Port": "VSCodeAPI/window/showInformationMessage",
				"Result": "boom",
				"ResultBytes": 4,
				"Stack": []
			}),
			crate::Support::Events::Event::Fn("VSCodeAPI/tasks/fetchTasks", 1, 1, false),
		],
	);

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/UI.json"))
		.expect("UI receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "ok"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "fail"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "scenarios"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "steps"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "missing"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "surfaces"), Some(2));

	assert_eq!(
		Receipt.pointer("/flows/ui~1ok").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/flows/ui~1fail").and_then(Value::as_u64),
		Some(1)
	);

	let Pids:Vec<u64> = Receipt
		.get("pids")
		.and_then(Value::as_array)
		.expect("pids array")
		.iter()
		.map(|Item| Item.as_u64().expect("pid"))
		.collect();

	assert_eq!(Pids, vec![42]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/observed"),
		vec!["command:water.hello", "view:water:water.view"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/missing"),
		vec!["menu:view/title:water.hello"]
	);

	assert!(crate::Support::Text::Strings::Fn(&Receipt, "/extra").is_empty());

	let Scenarios = Receipt
		.get("scenarios")
		.and_then(Value::as_array)
		.expect("scenarios array");

	let Scenario_Ids:Vec<&str> = Scenarios
		.iter()
		.map(|Item| Item.get("Id").and_then(Value::as_str).expect("id"))
		.collect();

	assert_eq!(
		Scenario_Ids,
		vec![
			"command:water.hello",
			"menu:view/title:water.hello",
			"view:water:water.view"
		]
	);

	let Failures = Receipt
		.get("failures")
		.and_then(Value::as_array)
		.expect("failures array");

	assert_eq!(Failures.len(), 1);

	assert_eq!(
		Failures[0].get("Step").and_then(Value::as_str),
		Some("view:water:water.view")
	);

	assert_eq!(
		Failures[0].get("Surface").and_then(Value::as_str),
		Some("VSCodeAPI/window/showInformationMessage")
	);

	assert_eq!(
		Failures[0].get("Flow").and_then(Value::as_str),
		Some("ui/fail")
	);

	assert_eq!(Failures[0].get("Error").and_then(Value::as_str), Some("boom"));

	assert!(
		Receipt
			.get("source")
			.and_then(Value::as_str)
			.expect("source")
			.ends_with("Harness/Extension/package.json")
	);
}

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
