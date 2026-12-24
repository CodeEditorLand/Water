//! # Parity::Test::Parity::Parity::Prefers_Harness_Events_And_Falls_Back_To_Root_Events: Prefers_Harness_Events_And_Falls_Back_To_Root_Events
//!
//! ## Contract
//!
//! - Leaf `Parity::Prefers_Harness_Events_And_Falls_Back_To_Root_Events` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves `Harness/Events.json` takes precedence over root `Events.json` and
/// the receipt digests only the file used.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[crate::Support::Events::Event::Fn("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	JSON::Write::Fn(
		&Dir.join("Events.json"),
		&json!([crate::Support::Events::Event::Fn("setNotebookTypeResolver", 2, 4, false)]),
	)
	.expect("write root events");

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Parity::Fn::Fn::Fn(&Dir).expect("harness run"), "/match"),
		vec!["registerHoverProvider"]
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.pointer("/digests/Harness~1Events.json").is_some());

	assert!(Receipt.pointer("/digests/Events.json").is_none());

	std::fs::remove_file(Dir.join("Harness").join("Events.json"))
		.expect("remove harness events");

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Parity::Fn::Fn::Fn(&Dir).expect("root run"), "/match"),
		vec!["setNotebookTypeResolver"]
	);

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert!(Receipt.pointer("/digests/Events.json").is_some());

	assert!(Receipt.pointer("/digests/Harness~1Events.json").is_none());
}
