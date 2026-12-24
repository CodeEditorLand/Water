//! # Parity::Test::Parity::Differential::Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs: Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs
//!
//! ## Contract
//!
//! - Leaf `Differential::Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves differential cases are seeded, bounded, deterministic, digest each
/// seed and classify result/error/chain diffs plus expected failures.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Surfaces::Write_Surfaces::Fn(
		&Dir,
		&[
			("registerHoverProvider", "Native"),
			("setNotebookTypeResolver", "Discard"),
		],
	);

	crate::Support::Surfaces::Write_Native::Fn(&Dir, &[("registerHoverProvider", "pure", "a", "r")]);

	let Error_Row = json!({
		"Args": "b",
		"ArgsBytes": 1,
		"DurationMS": 0,
		"Error": false,
		"Flow": "flow",
		"PID": 1,
		"Port": "registerHoverProvider",
		"Result": "other",
		"ResultBytes": 5,
		"Stack": ["registerHoverProvider"]
	});

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&[
			json!({
				"Args": "a",
				"ArgsBytes": 1,
				"DurationMS": 0,
				"Error": false,
				"Flow": "flow",
				"PID": 1,
				"Port": "registerHoverProvider",
				"Result": "r",
				"ResultBytes": 1,
				"Stack": ["registerHoverProvider"]
			}),
			Error_Row,
			json!({
				"Args": "e",
				"ArgsBytes": 1,
				"DurationMS": 0,
				"Error": true,
				"Flow": "fuzz/fail",
				"PID": 1,
				"Port": "VSCodeAPI/tasks/fetchTasks",
				"Result": "boom",
				"ResultBytes": 4,
				"Stack": ["VSCodeAPI/tasks/fetchTasks"]
			}),
		],
	);

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("differential receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "events"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "calls"), Some(9));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "cases"), Some(9));

	assert!(crate::Support::Text::Count::Fn(&Receipt, "expected").unwrap_or(0) > 0);

	let Cases =
		Receipt.get("cases").and_then(Value::as_array).expect("cases array");

	assert_eq!(Cases.len(), 9);

	let Kinds_Of = |Item:&Value| -> Vec<String> {
		Item.get("Kinds")
			.and_then(Value::as_array)
			.expect("kinds array")
			.iter()
			.filter_map(Value::as_str)
			.map(str::to_string)
			.collect()
	};

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("registerHoverProvider")
			&& Item.get("Match").and_then(Value::as_bool) == Some(true)
			&& Kinds_Of(Item).is_empty()
	}));

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("registerHoverProvider")
			&& Item.get("Match").and_then(Value::as_bool) == Some(false)
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Result")
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Error")
	}));

	assert!(Cases.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("VSCodeAPI/tasks/fetchTasks")
			&& Kinds_Of(Item).iter().any(|Kind| Kind == "Chain")
	}));

	assert_eq!(
		Receipt.pointer("/classes/Native_Mismatch").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Receipt.pointer("/classes/Expected_Failure").and_then(Value::as_u64),
		Some(2)
	);

	let Diffs =
		Receipt.get("diffs").and_then(Value::as_array).expect("diffs array");

	assert!(
		Diffs.iter().all(|Item| {
			Item.get("Class").and_then(Value::as_str).is_some()
		})
	);

	assert!(Diffs.iter().any(|Item| {
		Item.get("Surface").and_then(Value::as_str)
			== Some("VSCodeAPI/tasks/fetchTasks")
			&& Item.get("Class").and_then(Value::as_str)
				== Some("Expected_Failure")
			&& Item.get("Expected").and_then(Value::as_bool) == Some(true)
	}));

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	assert_eq!(Seeds.len(), 3);

	let Seed_Digests:Vec<&str> = Seeds
		.iter()
		.map(|Item| {
			let Digest = Item
				.get("digest")
				.and_then(Value::as_str)
				.expect("seed digest");

			crate::Support::Text::Assert_Digest::Fn(Digest, "seed digest");

			Digest
		})
		.collect();

	assert_ne!(Seed_Digests[0], Seed_Digests[1]);

	// Bounded sampling: 120 calls cap at SAMPLE (96) per fixed seed.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(&Dir, &{
		let Eliminated:Vec<Value> = (0..120)
			.map(|Index| {
				crate::Support::Events::Event_Sample::Fn(
					"VSCodeAPI/languages/registerHoverProvider",
					false,
					&format!("a{Index}"),
					"r",
				)
			})
			.collect();

		Eliminated
	});

	let _ = Parity::Fn::Fn::Fn(&Dir).expect("bounded parity");

	let Receipt = JSON::Read::Fn(&Dir.join("receipts/Differential.json"))
		.expect("bounded differential receipt parses");

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "events"), Some(120));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "calls"), Some(288));

	assert_eq!(crate::Support::Text::Count::Fn(&Receipt, "cases"), Some(288));

	assert_eq!(
		Receipt
			.get("cases")
			.and_then(Value::as_array)
			.expect("cases array")
			.len(),
		288
	);

	let Seeds =
		Receipt.get("seeds").and_then(Value::as_array).expect("seeds array");

	for Seed in Seeds.iter() {
		assert_eq!(Seed.get("calls").and_then(Value::as_u64), Some(96));

		crate::Support::Text::Assert_Digest::Fn(
			Seed.get("digest").and_then(Value::as_str).expect("seed digest"),
			"bounded seed digest",
		);
	}

	let Cases_Text = serde_json::to_string(Receipt.get("cases").unwrap())
		.expect("cases serialize");

	assert_eq!(
		Receipt.pointer("/digests/cases").and_then(Value::as_str),
		Some(crate::Support::Text::Digest_Bytes::Fn(&Cases_Text).as_str())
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
