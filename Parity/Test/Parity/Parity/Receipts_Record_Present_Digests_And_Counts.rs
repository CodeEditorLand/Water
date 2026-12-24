//! # Parity::Test::Parity::Parity::Receipts_Record_Present_Digests_And_Counts: Receipts_Record_Present_Digests_And_Counts
//!
//! ## Contract
//!
//! - Leaf `Parity::Receipts_Record_Present_Digests_And_Counts` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves receipts record the same counts and lowercase sha256 digests for
/// every present optional and required input.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Optional::Fn(&Dir);

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[crate::Support::Events::Event::Fn("VSCodeAPI/languages/registerHoverProvider", 4, 8, false)],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Parity.json"))
		.expect("receipt parses");

	assert_eq!(Receipt.get("counts"), Value.get("counts"));

	for Key in [
		"candidate",
		"feasible",
		"independent",
		"proven",
		"reference",
		"status",
	] {
		assert_eq!(
			Receipt.get(Key),
			Value.get(Key),
			"receipt metadata drifted for {Key}"
		);
	}

	let Digests = Receipt
		.get("digests")
		.and_then(|Item| Item.as_object())
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Coverage.json",
			"Dictionary.json",
			"Map/Mountain.json",
			"Reverse.json",
			"Schema.json"
		])
	);

	for (Name, Item) in Digests.iter() {
		let Actual = Item.as_str().expect("digest string");

		assert_eq!(
			Actual,
			crate::Support::Text::Digest_File::Fn(&Dir.join(Name)).as_str(),
			"digest drifted for {Name}"
		);

		assert_eq!(Actual.len(), 64);

		assert!(
			Actual.chars().all(|Char| {
				Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
			}),
			"digest not lowercase hex for {Name}: {Actual}"
		);
	}
}
