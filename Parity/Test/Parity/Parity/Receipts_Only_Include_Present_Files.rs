//! # Parity::Test::Parity::Parity::Receipts_Only_Include_Present_Files: Receipts_Only_Include_Present_Files
//!
//! ## Contract
//!
//! - Leaf `Parity::Receipts_Only_Include_Present_Files` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves receipts include only files that are present.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[crate::Support::Events::Event::Fn("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Dictionary.json",
			"Schema.json"
		])
	);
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
