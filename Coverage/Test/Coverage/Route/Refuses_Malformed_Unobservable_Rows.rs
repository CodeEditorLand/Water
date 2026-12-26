//! # Coverage::Test::Coverage::Route::Refuses_Malformed_Unobservable_Rows: Refuses_Malformed_Unobservable_Rows
//!
//! ## Contract
//!
//! - Leaf `Route::Refuses_Malformed_Unobservable_Rows` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks refusals for malformed `Unobservable.json` shapes and rows.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	// Malformed JSON.
	std::fs::write(Dir.join("Unobservable.json"), "{ not json")
		.expect("write malformed Unobservable.json");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("malformed unobservable JSON");

	assert!(Error.contains("Unobservable.json"), "unexpected error: {Error}");

	// Non-array top-level shape.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!({
			"Surface": "VSCodeAPI/tasks/fetchTasks",
			"Witness": "witness"
		}),
	)
	.expect("write non-array Unobservable.json");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-array unobservable");

	assert!(
		Error.contains("expected an array of unobservable rows"),

		"unexpected error: {Error}"
	);

	// Row missing Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Witness": "witness" }]),
	)
	.expect("write missing Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");

	// Row with non-string Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": 1, "Witness": "witness" }]),
	)
	.expect("write non-string Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-string unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");

	// Row with empty Surface.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": "   ", "Witness": "witness" }]),
	)
	.expect("write empty Surface row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("empty unobservable Surface");

	assert!(Error.contains("`Surface`"), "unexpected error: {Error}");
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
