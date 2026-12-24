//! # Reverse::Test::Reverse::Refuse::Refuses_Missing_Inputs_And_Malformed_JSON: Refuses_Missing_Inputs_And_Malformed_JSON
//!
//! ## Contract
//!
//! - Leaf `Refuse::Refuses_Missing_Inputs_And_Malformed_JSON` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts every missing or malformed input and every bad `Port` returns the
/// documented `Err`.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	// Dictionary missing.
	let Error = Reverse::Fn::Fn(&Dir).expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	// Map missing.
	let Error = Reverse::Fn::Fn(&Dir).expect_err("missing map");

	assert!(Error.contains("Map_Missing"), "unexpected error: {Error}");

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	// Events missing (neither Harness/Events.json nor Events.json).
	let Error = Reverse::Fn::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "unexpected error: {Error}");

	// Events malformed.
	std::fs::write(Dir.join("Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Reverse::Fn::Fn(&Dir).expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	std::fs::remove_file(Dir.join("Events.json")).expect("remove bad events");

	// Event row without a string Port.
	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &["hoverProvider"]);

	JSON::Write::Fn(&Dir.join("Events.json"), &json!([{ "Flow": "flow" }]))
		.expect("write portless event");

	let Error = Reverse::Fn::Fn(&Dir).expect_err("portless event");

	assert!(
		Error.contains("missing string `Port`"),
		"unexpected error: {Error}"
	);

	// Empty Port.
	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &[""]);

	let Error = Reverse::Fn::Fn(&Dir).expect_err("empty port");

	assert!(Error.contains("empty `Port`"), "unexpected error: {Error}");

	// Missing Schema.json.
	let Bare = Root.path().join("Bare");

	std::fs::create_dir_all(&Bare).expect("create bare dir");

	crate::Support::Fixture::Write_Map::Fn(&Bare);

	crate::Support::Fixture::Write_Events_Root::Fn(&Bare, &["hoverProvider"]);

	let Error = Reverse::Fn::Fn(&Bare).expect_err("missing schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");

	// Malformed Schema.json.
	std::fs::write(Bare.join("Schema.json"), "{ not json")
		.expect("write bad schema");

	let Error = Reverse::Fn::Fn(&Bare).expect_err("bad schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
