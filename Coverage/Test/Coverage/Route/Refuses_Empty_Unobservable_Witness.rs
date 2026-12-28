//! # Coverage::Test::Coverage::Route::Refuses_Empty_Unobservable_Witness: Refuses_Empty_Unobservable_Witness
//!
//! ## Contract
//!
//! - Leaf `Route::Refuses_Empty_Unobservable_Witness` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks refusals for missing, non-string or empty `Witness` rows.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	// Row missing Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks" }]),
	)
	.expect("write missing Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with empty Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": "" }]),
	)
	.expect("write empty Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("empty unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with whitespace-only Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": "   " }]),
	)
	.expect("write whitespace Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("whitespace unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");

	// Row with non-string Witness.
	JSON::Write::Fn(
		&Dir.join("Unobservable.json"),

		&json!([{ "Surface": "VSCodeAPI/tasks/fetchTasks", "Witness": 1 }]),
	)
	.expect("write non-string Witness row");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("non-string unobservable Witness");

	assert!(Error.contains("`Witness`"), "unexpected error: {Error}");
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
