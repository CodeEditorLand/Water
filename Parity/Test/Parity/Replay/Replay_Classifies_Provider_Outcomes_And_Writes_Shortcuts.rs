//! # Parity::Test::Parity::Replay::Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts: Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts
//!
//! ## Contract
//!
//! - Leaf `Replay::Replay_Classifies_Provider_Outcomes_And_Writes_Shortcuts` of
//!   `Parity::Test::Parity`; the parent router contract applies.

/// Proves bounded `Args`/`Result` samples load into replay and every provider
/// outcome is counted and diffed, while `Shortcuts.json` is written.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Surfaces::Write_Surfaces::Fn(
		&Dir,

		&[
			("registerHoverProvider", "Native"),

			("setNotebookTypeResolver", "Discard"),

			("VSCodeAPI/tasks/fetchTasks", "Relay"),

			("VSCodeAPI/tasks/registerTaskProvider", "Passthrough"),
		],
	);

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&vec![
			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				false,

				"{\"a\":1}",

				"{\"ok\":true}",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				false,

				"{\"b\":2}",

				"{\"ok\":false}",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				false,

				"",

				"",
			),

			crate::Support::Events::Event_Sample::Fn(
				"setNotebookTypeResolver",

				false,

				"[]",

				"",
			),

			crate::Support::Events::Event_Sample::Fn(
				"setNotebookTypeResolver",

				false,

				"[1]",

				"x",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				false,

				"{}",

				"r",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				false,

				"q",

				"r",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				true,

				"err",

				"boom",
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let Replay =
		JSON::Read::Fn(&Dir.join("Replay.json")).expect("Replay.json parses");

	assert_eq!(
		Replay.get("basis").and_then(Value::as_str),

		Some("recorded_samples_vs_generated_native_table")
	);

	assert_eq!(Replay.pointer("/counts/args").and_then(Value::as_u64), Some(6));

	assert_eq!(
		Replay.pointer("/counts/match").and_then(Value::as_u64),

		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/mismatch").and_then(Value::as_u64),

		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped").and_then(Value::as_u64),

		Some(2)
	);

	let Diffs =
		Replay.get("diffs").and_then(Value::as_array).expect("diffs array");

	assert_eq!(Diffs.len(), 3);

	let Surfaces:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Surface").and_then(Value::as_str).expect("diff surface")
		})
		.collect();

	assert_eq!(
		Surfaces,

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",

			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		Diffs[0].get("Replayed").and_then(Value::as_str),

		Some("Err:Relay:VSCodeAPI/tasks/fetchTasks")
	);

	assert_eq!(
		Diffs[1].get("Replayed").and_then(Value::as_str),

		Some("Err:Passthrough:VSCodeAPI/tasks/registerTaskProvider")
	);

	assert_eq!(Diffs[2].get("Replayed").and_then(Value::as_str), Some(""));

	assert_eq!(
		Diffs[0].get("Class").and_then(Value::as_str),

		Some("Provider_Relay")
	);

	assert_eq!(Diffs[0].get("Expected").and_then(Value::as_bool), Some(true));

	assert_eq!(
		Diffs[1].get("Class").and_then(Value::as_str),

		Some("Provider_Passthrough")
	);

	assert_eq!(Diffs[1].get("Expected").and_then(Value::as_bool), Some(true));

	assert_eq!(
		Diffs[2].get("Class").and_then(Value::as_str),

		Some("Provider_Discard")
	);

	assert_eq!(Diffs[2].get("Expected").and_then(Value::as_bool), Some(false));

	assert_eq!(
		Replay.pointer("/counts/expected").and_then(Value::as_u64),

		Some(2)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped_error").and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped_args").and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Passthrough").and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Relay").and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		Replay.pointer("/classes/Provider_Discard").and_then(Value::as_u64),

		Some(1)
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.get("replay").is_none(), "receipt must not carry replay");

	assert_eq!(Receipt.get("reference"), Value.get("reference"));

	assert_eq!(Receipt.get("candidate"), Value.get("candidate"));

	assert_eq!(Receipt.get("independent"), Value.get("independent"));

	assert_eq!(Receipt.get("feasible"), Value.get("feasible"));

	assert_eq!(Receipt.get("proven"), Value.get("proven"));

	assert_eq!(Receipt.get("status"), Value.get("status"));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Shortcuts.json"))
			.expect("shortcuts parses")
			.pointer("/counts/proposed")
			.and_then(Value::as_u64),

		Some(0)
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
