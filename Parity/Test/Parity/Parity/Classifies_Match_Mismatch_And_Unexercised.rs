//! # Parity::Test::Parity::Parity::Classifies_Match_Mismatch_And_Unexercised: Classifies_Match_Mismatch_And_Unexercised
//!
//! ## Contract
//!
//! - Leaf `Parity::Classifies_Match_Mismatch_And_Unexercised` of
//!   `Parity::Test::Parity`; the parent router contract applies.

/// Proves declared/alias/field counts and match/mismatch/unexercised
/// classification, plus the `Parity.json` top-level and count key sets.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&vec![
			crate::Support::Events::Event::Fn(
				"completionProvider",

				4,

				8,

				false,
			),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				4,

				8,

				false,
			),

			crate::Support::Events::Event::Fn("hoverProvider", 2, 4, false),

			crate::Support::Events::Event::Fn("hoverProvider", 2, 4, false),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				1,

				0,

				true,
			),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				3,

				1,

				false,
			),

			crate::Support::Events::Event::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				3,

				2,

				false,
			),

			crate::Support::Events::Event::Fn(
				"Node/fs/readFileSync",

				1,

				0,

				false,
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	// Declared = 2 schema methods (setNotebookTypeResolver,
	// registerHoverProvider) + 2 distinct dictionary surfaces; the dictionary's
	// full-path `VSCodeAPI/languages/registerHoverProvider` aliases the schema
	// method and is counted as `aliases`, and the 2 interface fields
	// (hoverProvider, completionProvider) are excluded and counted as
	// `fields`. Observed = 3: registerHoverProvider wins over the alias
	// (schema-first), plus fetchTasks and registerTaskProvider; the field
	// ports and Node port are unmatched and not declared.
	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "fields"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unexercised"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "expected"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "mismatch"), Some(2));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/aliases"),

		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/match"),

		vec!["registerHoverProvider"]
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/expected").is_empty());

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/mismatch"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unexercised"),

		vec!["setNotebookTypeResolver"]
	);

	let Top:BBTreeSet<&str> = Value
		.as_object()
		.expect("object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		Top,

		BBTreeSet::from([
			"aliases",

			"candidate",

			"counts",

			"expected",

			"feasible",

			"independent",

			"match",

			"mismatch",

			"proven",

			"reference",

			"status",

			"unexercised"
		])
	);

	assert_eq!(
		Value.get("reference").and_then(Value::as_str),

		Some("pinned VS Code")
	);

	assert_eq!(
		Value.get("candidate").and_then(Value::as_str),

		Some("emitted Rust")
	);

	assert_eq!(Value.get("independent").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("feasible").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("proven").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("status").and_then(Value::as_str), Some("Not_Proven"));

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let CountKeys:BBTreeSet<&str> = Value
		.get("counts")
		.and_then(|Item| Item.as_object())
		.expect("counts object")
		.keys()
		.map(|Key| Key.as_str())
		.collect();

	assert_eq!(
		CountKeys,

		BBTreeSet::from([
			"aliases",

			"declared",

			"expected",

			"fields",

			"match",

			"mismatch",

			"observed",

			"unexercised"
		])
	);

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Parity.json")).expect("Parity.json parses"),

		Value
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
