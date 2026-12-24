//! # Parity::Test::Parity::Differential::Differential_Receipt_Records_Seeds_Digests_And_Counts: Differential_Receipt_Records_Seeds_Digests_And_Counts
//!
//! ## Contract
//!
//! - Leaf `Differential::Differential_Receipt_Records_Seeds_Digests_And_Counts` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves the differential receipt records the fixed seeds, parity counts,
/// policy counts, input digests and deterministic repeated output.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Surfaces::Write_Surfaces::Fn(
		&Dir,
		&[
			("registerHoverProvider", "Native"),
			("setNotebookTypeResolver", "Discard"),
			("VSCodeAPI/tasks/fetchTasks", "Relay"),
			("VSCodeAPI/tasks/registerTaskProvider", "Passthrough"),
		],
	);

	JSON::Write::Fn(
		&Dir.join("Policy.json"),
		&json!({
			"surfaces": [
				{
					"Effect": "Pure",
					"Strategy": "Cache",
					"Surface": "registerHoverProvider"
				},
				{
					"Effect": "Read",
					"Strategy": "Direct",
					"Surface": "VSCodeAPI/tasks/fetchTasks"
				}
			]
		}),
	)
	.expect("write Policy.json");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[
			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/languages/registerHoverProvider",
				false,
				"a",
				"r",
			),
			crate::Support::Events::Event_Sample::Fn("setNotebookTypeResolver", false, "b", "r"),
			crate::Support::Events::Event_Sample::Fn("VSCodeAPI/tasks/fetchTasks", false, "c", "r"),
			crate::Support::Events::Event_Sample::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",
				false,
				"d",
				"r",
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("differential receipt parses");

	assert_eq!(
		Receipt.pointer("/counts/seeds").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Receipt.pointer("/counts/events").and_then(Value::as_u64),
		Some(4)
	);

	assert_eq!(
		Receipt.pointer("/counts/calls").and_then(Value::as_u64),
		Some(12)
	);

	assert_eq!(
		Receipt.pointer("/counts/cases").and_then(Value::as_u64),
		Some(12)
	);

	assert_eq!(
		Receipt.pointer("/seed/primary").and_then(Value::as_u64),
		Some(459)
	);

	assert_eq!(
		Receipt.pointer("/seed/sample").and_then(Value::as_u64),
		Some(96)
	);

	assert_eq!(
		Receipt
			.pointer("/seed/fixed")
			.and_then(Value::as_array)
			.expect("fixed seeds array")
			.iter()
			.filter_map(Value::as_u64)
			.collect::<Vec<u64>>(),
		vec![459, 7, 20261220]
	);

	assert_eq!(
		Receipt.pointer("/gap/feasible").and_then(Value::as_bool),
		Some(false)
	);

	for Key in ["upstream", "tiles", "chains", "reason"] {
		assert!(
			!Receipt
				.pointer(&format!("/gap/{Key}"))
				.and_then(Value::as_str)
				.expect("gap field")
				.is_empty(),
			"empty gap field {Key}"
		);
	}

	assert_eq!(Receipt.get("parity"), Value.get("counts"));

	assert_eq!(
		Receipt.pointer("/policy/present").and_then(Value::as_bool),
		Some(true)
	);

	assert_eq!(
		Receipt.pointer("/policy/surfaces").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/policy/strategies/Cache").and_then(Value::as_u64),
		Some(1)
	);

	assert_eq!(
		Receipt.pointer("/policy/effects/Pure").and_then(Value::as_u64),
		Some(1)
	);

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	let Seed_Ids:Vec<u64> = Seeds
		.iter()
		.map(|Item| Item.get("seed").and_then(Value::as_u64).expect("seed"))
		.collect();

	assert_eq!(Seed_Ids, vec![459, 7, 20261220]);

	for Item in Seeds.iter() {
		crate::Support::Text::Assert_Digest::Fn(
			Item.get("digest").and_then(Value::as_str).expect("seed digest"),
			"seed digest",
		);
	}

	let Cases =
		Receipt.get("cases").and_then(Value::as_array).expect("cases array");

	assert_eq!(Cases.len(), 12);

	for Item in Cases.iter() {
		for Key in ["ArgsDigest", "Digest", "TileDigest", "UpstreamDigest"] {
			let Digest = Item
				.get(Key)
				.and_then(Value::as_str)
				.expect("case digest field");

			crate::Support::Text::Assert_Digest::Fn(Digest, Key);
		}

		assert!(Item.get("Seed").and_then(Value::as_u64).is_some());

		assert!(Item.get("Surface").and_then(Value::as_str).is_some());

		assert!(Item.get("Match").and_then(Value::as_bool).is_some());

		assert!(Item.get("Kinds").and_then(Value::as_array).is_some());
	}

	let Digests = Receipt
		.get("digests")
		.and_then(Value::as_object)
		.expect("digests object");

	let Keys:BBTreeSet<&str> = Digests.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"Harness/Events.json",
			"Parity.json",
			"Policy.json",
			"cases",
			"surfaces"
		])
	);

	for (Key, Name) in [
		("Harness/Events.json", "Harness/Events.json"),
		("Parity.json", "Parity.json"),
		("Policy.json", "Policy.json"),
		("surfaces", "Mountain/Configuration/Generated/Water/Surfaces.rs"),
	] {
		assert_eq!(
			Digests.get(Key).and_then(Value::as_str),
			Some(crate::Support::Text::Digest_File::Fn(&Dir.join(Name)).as_str()),
			"digest drifted for {Key}"
		);
	}

	assert_eq!(
		Digests.get("cases").and_then(Value::as_str),
		Some(
			crate::Support::Text::Digest_Bytes::Fn(
				&serde_json::to_string(Receipt.get("cases").unwrap())
					.expect("cases serialize")
			)
			.as_str()
		)
	);

	let First = std::fs::read_to_string(Dir.join("receipts/Differential.json"))
		.expect("first differential receipt");

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("second parity");

	assert_eq!(
		First,
		std::fs::read_to_string(Dir.join("receipts/Differential.json"))
			.expect("second differential receipt")
	);
}
