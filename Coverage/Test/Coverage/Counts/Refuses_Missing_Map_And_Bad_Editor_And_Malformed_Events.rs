//! # Coverage::Test::Coverage::Counts::Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events: Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events
//!
//! ## Contract
//!
//! - Leaf `Counts::Refuses_Missing_Map_And_Bad_Editor_And_Malformed_Events` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks refusals for a missing dictionary or map, malformed events and an
/// Editor without schema sources.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	// Dictionary missing.
	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	// Map missing.
	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing map");

	assert!(Error.contains("Map_Missing"), "unexpected error: {Error}");

	crate::Support::Model::Write_Map::Fn(&Dir);

	// Events malformed.
	std::fs::write(Dir.join("Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	std::fs::remove_file(Dir.join("Events.json")).expect("remove bad events");

	// No Schema.json and no Editor sources.
	let Bare = Root.path().join("Bare");

	std::fs::create_dir_all(&Bare).expect("create bare water dir");

	crate::Support::Model::Write_Map::Fn(&Bare);

	let Error = Coverage::Fn(&Bare, &Root.path().join("Missing"))
		.expect_err("bad editor");

	assert!(
		Error.contains("schema sources not found"),

		"unexpected error: {Error}"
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
