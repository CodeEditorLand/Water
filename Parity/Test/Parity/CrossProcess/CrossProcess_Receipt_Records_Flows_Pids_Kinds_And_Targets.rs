//! # Parity::Test::Parity::CrossProcess::CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets: CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets
//!
//! ## Contract
//!
//! - Leaf `CrossProcess::CrossProcess_Receipt_Records_Flows_Pids_Kinds_And_Targets` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves the cross-process receipt groups flows by PID, classifies process
/// kinds and splits CDP versus renderer targets from run metadata.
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
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 10),
		Row("ExtHostRPC/ExtHostCommands", "rpc/1", 11),
		Row("Node/child_process/spawn", "child/1", 10),
		Row("Node/worker_threads/Worker", "worker/1", 12),
		Row("MessagePort/postMessage", "port/1", 10),
		Row("CDP/Runtime.evaluate", "cdp/1", 10),
		Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
		Row("Node/fs/readFileSync", "flow", 10),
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

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "events"), Some(8));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "flows"), Some(7));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "pids"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "crossProcessFlows"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "rpc"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "child"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "worker"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "messageport"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "cdp"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "renderer"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "inprocess"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "targets"), Some(2));

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/crossProcessFlows"), vec!["rpc/1"]);

	let Flows =
		Receipt.get("flows").and_then(Value::as_array).expect("flows array");

	assert_eq!(Flows.len(), 7);

	let RPC = Flows
		.iter()
		.find(|Item| Item.get("Flow").and_then(Value::as_str) == Some("rpc/1"))
		.expect("rpc flow");

	assert_eq!(RPC.get("Events").and_then(Value::as_u64), Some(2));

	assert_eq!(
		RPC.get("PIDs")
			.and_then(Value::as_array)
			.expect("flow pids")
			.iter()
			.filter_map(Value::as_u64)
			.collect::<Vec<u64>>(),
		vec![10, 11]
	);

	assert_eq!(
		RPC.get("Kinds")
			.and_then(Value::as_array)
			.expect("flow kinds")
			.iter()
			.filter_map(Value::as_str)
			.collect::<Vec<&str>>(),
		vec!["RPC"]
	);

	assert_eq!(
		RPC.get("Surfaces")
			.and_then(Value::as_array)
			.expect("flow surfaces")
			.iter()
			.filter_map(Value::as_str)
			.collect::<Vec<&str>>(),
		vec!["ExtHostRPC/ExtHostCommands"]
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9231)
	);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9231/a"]
	);

	assert_eq!(
		Receipt.pointer("/variants/Renderer/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/variants/Renderer/flows"), vec!["ui/ok"]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/events").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_File::Fn(&EventsPath).as_str())
	);
}
