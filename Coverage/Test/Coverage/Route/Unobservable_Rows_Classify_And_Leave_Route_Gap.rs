//! # Coverage::Test::Coverage::Route::Unobservable_Rows_Classify_And_Leave_Route_Gap: Unobservable_Rows_Classify_And_Leave_Route_Gap
//!
//! ## Contract
//!
//! - Leaf `Route::Unobservable_Rows_Classify_And_Leave_Route_Gap` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that `Unobservable.json` rows join `route/unobservable`, stay out
/// of `route/gap`, and stay sorted and deterministic.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),

		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/extraTask"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Model::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events::Fn(
		&Dir,

		&["completionProvider", "VSCodeAPI/languages/registerHoverProvider"],
	);

	crate::Support::Fixture::Write_Unobservable::Fn(
		&Dir,

		&[
			("VSCodeAPI/tasks/registerTaskProvider", "witness b"),

			("VSCodeAPI/tasks/fetchTasks", "witness a"),
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/unobservable").and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value
			.pointer("/route/counts/unobservable")
			.and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unobservable"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/unobservable"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/gap"),

		vec!["VSCodeAPI/tasks/extraTask"]
	);

	assert!(crate::Support::Text::Sorted::Fn(
		&crate::Support::Text::Strings::Fn(&Value, "/route/unobservable")
	));

	assert!(crate::Support::Text::Sorted::Fn(
		&crate::Support::Text::Strings::Fn(&Value, "/route/gap")
	));

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Coverage.json"))
			.expect("Coverage.json parses"),

		Value
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use tempfile::TempDir;

use Coverage::Coverage;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
