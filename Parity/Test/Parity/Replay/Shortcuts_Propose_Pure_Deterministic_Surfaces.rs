//! # Parity::Test::Parity::Replay::Shortcuts_Propose_Pure_Deterministic_Surfaces: Shortcuts_Propose_Pure_Deterministic_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Replay::Shortcuts_Propose_Pure_Deterministic_Surfaces` of
//!   `Parity::Test::Parity`; the parent router contract applies.

/// Proves `Shortcuts.json` proposes only `Pure` surfaces with deterministic
/// sampled calls, assigns namespace kinds and digests `Policy.json`.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),

		&json!({
			"surfaces": [
				"VSCodeAPI/commands/customCommand",
				"VSCodeAPI/languages/customGrammar",
				"VSCodeAPI/configuration/customDefault",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/conflict",
				"VSCodeAPI/tasks/failing"
			]
		}),
	)
	.expect("write Dictionary.json");

	JSON::Write::Fn(
		&Dir.join("Policy.json"),

		&json!({
			"surfaces": [
				{ "Effect": "Pure", "Surface": "VSCodeAPI/commands/customCommand" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/languages/customGrammar" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/configuration/customDefault" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/fetchTasks" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/conflict" },
				{ "Effect": "Pure", "Surface": "VSCodeAPI/tasks/failing" },
				{ "Effect": "Read", "Surface": "VSCodeAPI/tasks/registerTaskProvider" }
			]
		}),
	)
	.expect("write Policy.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&vec![
			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/commands/customCommand",

				false,

				"{\"x\":1}",

				"{\"y\":2}",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/commands/customCommand",

				false,

				"{\"x\":1}",

				"{\"y\":2}",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/languages/customGrammar",

				false,

				"g",

				"ok",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/configuration/customDefault",

				false,

				"d",

				"ok",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				false,

				"f",

				"ok",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				false,

				"",

				"",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/conflict",

				false,

				"c",

				"1",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/conflict",

				false,

				"c",

				"2",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/failing",

				false,

				"e",

				"ok",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/failing",

				true,

				"e",

				"",
			),

			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				false,

				"r",

				"ok",
			),
		],
	);

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Shortcuts =
		JSON::Read::Fn(&Dir.join("Shortcuts.json")).expect("shortcuts parses");

	assert_eq!(
		Shortcuts.pointer("/counts/proposed").and_then(Value::as_u64),

		Some(4)
	);

	assert_eq!(
		Shortcuts.pointer("/counts/entries").and_then(Value::as_u64),

		Some(4)
	);

	let List = Shortcuts
		.get("shortcuts")
		.and_then(Value::as_array)
		.expect("shortcuts array");

	let Pairs:Vec<(&str, &str)> = List
		.iter()
		.map(|Item| {
			(
				Item.get("Surface").and_then(Value::as_str).expect("surface"),

				Item.get("Kind").and_then(Value::as_str).expect("kind"),
			)
		})
		.collect();

	assert_eq!(
		Pairs,

		vec![
			("VSCodeAPI/commands/customCommand", "handler"),

			("VSCodeAPI/configuration/customDefault", "default"),

			("VSCodeAPI/languages/customGrammar", "grammar"),

			("VSCodeAPI/tasks/fetchTasks", "pure")
		]
	);

	let Fetch = &List[3];

	assert_eq!(Fetch.get("Provider").and_then(Value::as_str), Some("Native"));

	let Entries =
		Fetch.get("Entries").and_then(Value::as_array).expect("entries array");

	assert_eq!(Entries.len(), 1);

	assert_eq!(Entries[0].get("Args").and_then(Value::as_str), Some("f"));

	assert_eq!(Entries[0].get("Result").and_then(Value::as_str), Some("ok"));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
			.expect("receipt parses")
			.pointer("/digests/Policy.json")
			.and_then(Value::as_str)
			.expect("Policy.json digest"),

		crate::Support::Text::Digest_File::Fn(&Dir.join("Policy.json"))
			.as_str()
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
