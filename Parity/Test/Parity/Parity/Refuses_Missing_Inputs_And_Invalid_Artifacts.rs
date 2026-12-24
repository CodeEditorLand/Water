//! # Parity::Test::Parity::Parity::Refuses_Missing_Inputs_And_Invalid_Artifacts: Refuses_Missing_Inputs_And_Invalid_Artifacts
//!
//! ## Contract
//!
//! - Leaf `Parity::Refuses_Missing_Inputs_And_Invalid_Artifacts` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves missing schema, dictionary, events or reverse artifacts and
/// malformed events, schema, ports or reverse stubs are refused with the
/// expected error text.
#[test]
fn Fn() {
	// Missing schema.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::remove_file(Dir.join("Schema.json")).expect("remove schema");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("missing schema");

	assert!(Error.contains("Schema_Missing"), "unexpected error: {Error}");

	// Missing dictionary.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::remove_file(Dir.join("Dictionary.json"))
		.expect("remove dictionary");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("missing dictionary");

	assert!(Error.contains("Dictionary_Missing"), "unexpected error: {Error}");

	// Missing events.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("missing events");

	assert!(Error.contains("Events_Missing"), "unexpected error: {Error}");

	// Missing reverse artifacts.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::remove_dir_all(Dir.join("Reverse")).expect("remove reverse");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("missing reverse");

	assert!(Error.contains("Reverse_Missing"), "unexpected error: {Error}");

	// Malformed events.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	std::fs::create_dir_all(Dir.join("Harness")).expect("create harness dir");

	std::fs::write(Dir.join("Harness/Events.json"), "{ not json")
		.expect("write bad events");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("bad events");

	assert!(Error.contains("Events.json"), "unexpected error: {Error}");

	// Malformed schema.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::write(Dir.join("Schema.json"), "{ not json")
		.expect("write bad schema");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("bad schema");

	assert!(Error.contains("Schema.json"), "unexpected error: {Error}");

	// Event without a string Port.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[json!({ "Flow": "flow" })]);

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("portless event");

	assert!(
		Error.contains("missing string `Port`"),
		"unexpected error: {Error}"
	);

	// Empty Port.
	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("", 1, 0, false)]);

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("empty port");

	assert!(Error.contains("empty `Port`"), "unexpected error: {Error}");

	// Stub whose SURFACE disagrees with its file stem.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::write(
		Dir.join("Reverse/Mountain/Generated/hoverProvider.rs"),
		"pub const SURFACE: &str = \"completionProvider\";\n",
	)
	.expect("write bad stub");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("bad stub");

	assert!(
		Error.contains("Reverse_Stub_Invalid"),
		"unexpected error: {Error}"
	);

	// Missing schema-declared stub.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	std::fs::remove_file(
		Dir.join("Reverse/Mountain/Generated/hoverProvider.rs"),
	)
	.expect("remove stub");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("missing stub");

	assert!(
		Error.contains("Reverse_Stub_Missing"),
		"unexpected error: {Error}"
	);

	// Malformed Surfaces.rs.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &[crate::Support::Events::Event::Fn("completionProvider", 4, 8, false)]);

	let Surfaces = Dir
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Surfaces.rs");

	std::fs::create_dir_all(Surfaces.parent().expect("surfaces parent"))
		.expect("create generated dir");

	std::fs::write(&Surfaces, "pub const SURFACES: &[Row] = &[")
		.expect("write bad Surfaces.rs");

	let Error = Parity::Fn::Fn::Fn(&Dir).expect_err("bad surfaces");

	assert!(Error.contains("Surfaces.rs"), "unexpected error: {Error}");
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
