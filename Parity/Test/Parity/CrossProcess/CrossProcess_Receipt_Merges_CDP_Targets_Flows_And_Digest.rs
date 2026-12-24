//! # Parity::Test::Parity::CrossProcess::CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest: CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest
//!
//! ## Contract
//!
//! - Leaf `CrossProcess::CrossProcess_Receipt_Merges_CDP_Targets_Flows_And_Digest` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves the cross-process receipt merges `Harness/CDP.json` rows and targets,
/// unions inspector ports from both event sources, and reports CDP flows and
/// the CDP events digest.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	let Row = |Port:&str, Flow:&str, Pid:u64| {
		json!({
			"ArgsBytes": 0,
			"DurationMS": 0,
			"Error": false,
			"Flow": Flow,
			"PID": Pid,
			"Port": Port,
			"ResultBytes": 0,
			"Stack": []
		})
	};

	let Items = vec![
		Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 10),
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
		Row("CDP/switch", "cdp/shared", 10),
	];

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"drained": [{
				"events": Items.clone(),
				"target": "ws://127.0.0.1:9231/a"
			}],
			"events": Items,
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write events metadata");

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
				"events": vec![
			Row("CDP/Runtime.evaluate", "cdp/shared", 20),
			Row("Shock/Drain", "cdp/2", 20),
		],
				"port": 9222,
				"targets": [
					"ws://127.0.0.1:9222/cdp",
					"ws://127.0.0.1:9231/a",
					"ws://127.0.0.1:58403/b"
				]
			}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "events"), Some(5));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "flows"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "pids"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "crossProcessFlows"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "cdp"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "renderer"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "rpc"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "targets"), Some(3));

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/crossProcessFlows"), vec!["cdp/shared"]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/CDP/flows"),
		vec!["cdp/2", "cdp/shared"]
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9231)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9222/cdp", "ws://127.0.0.1:9231/a"]
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/variants/Renderer/flows"), vec!["ui/ok"]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_File::Fn(&CDP_Path).as_str())
	);

	assert_eq!(
		Receipt.pointer("/digests/events").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_File::Fn(&EventsPath).as_str())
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
