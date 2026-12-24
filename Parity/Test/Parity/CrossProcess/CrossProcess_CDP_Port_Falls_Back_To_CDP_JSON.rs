//! # Parity::Test::Parity::CrossProcess::CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON: CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON
//!
//! ## Contract
//!
//! - Leaf `CrossProcess::CrossProcess_CDP_Port_Falls_Back_To_CDP_JSON` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves the CDP variant falls back to the `Harness/CDP.json` port when the
/// events metadata carries no inspector port.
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

	let EventsPath = Dir.join("Harness/Events.json");

	std::fs::create_dir_all(EventsPath.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&EventsPath,
		&json!({
			"events": [Row("Node/fs/readFileSync", "flow", 1)],
			"targets": ["ws://127.0.0.1:58403/b"]
		}),
	)
	.expect("write events metadata");

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
			"events": [Row("CDP/Runtime.evaluate", "cdp/1", 2)],
			"port": 9222,
			"targets": ["ws://127.0.0.1:9222/cdp"]
		}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(
		Receipt.pointer("/variants/CDP/port").and_then(Value::as_u64),
		Some(9222)
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/variants/CDP/flows"), vec!["cdp/1"]);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/CDP/targets"),
		vec!["ws://127.0.0.1:9222/cdp"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Receipt, "/variants/Renderer/targets"),
		vec!["ws://127.0.0.1:58403/b"]
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_File::Fn(&CDP_Path).as_str())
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
