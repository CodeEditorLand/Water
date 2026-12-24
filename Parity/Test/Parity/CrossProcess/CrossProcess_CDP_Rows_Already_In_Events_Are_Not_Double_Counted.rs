//! # Parity::Test::Parity::CrossProcess::CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted: CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted
//!
//! ## Contract
//!
//! - Leaf `CrossProcess::CrossProcess_CDP_Rows_Already_In_Events_Are_Not_Double_Counted` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves `Harness/CDP.json` rows already present in `Harness/Events.json`
/// are multiset-subtracted instead of double-counted, while novel CDP rows are
/// still appended.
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
		Row("CDP/switch", "cdp/shared", 10),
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

	let CDP_Path = Dir.join("Harness/CDP.json");

	JSON::Write::Fn(
		&CDP_Path,
		&json!({
			"events": [
				Row("CDP/switch", "cdp/shared", 10),
				Row("VSCodeAPI/window/showInformationMessage", "ui/ok", 12),
				Row("CDP/Runtime.evaluate", "cdp/shared", 20)
			],
			"port": 9231,
			"targets": [
				"ws://127.0.0.1:9231/a",
				"ws://127.0.0.1:58403/b"
			]
		}),
	)
	.expect("write CDP metadata");

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/CrossProcess.json"))
		.expect("cross-process receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "events"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "flows"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "cdp"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "renderer"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "inprocess"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "rpc"), Some(0));

	assert_eq!(crate::Support::Text::Strings::Fn(&Receipt, "/crossProcessFlows"), vec!["cdp/shared"]);

	assert_eq!(
		Receipt.pointer("/variants/CDP/events").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/variants/Renderer/events").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/digests/cdpEvents").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_File::Fn(&CDP_Path).as_str())
	);
}
