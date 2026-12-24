//! # Parity::Test::Parity::Replay::Replay_Consults_Generated_Native_Table: Replay_Consults_Generated_Native_Table
//!
//! ## Contract
//!
//! - Leaf `Replay::Replay_Consults_Generated_Native_Table` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Proves replay consults the generated `NATIVE` handler table: a single table
/// result wins over conflicting recorded rows, duplicate table results are
/// ambiguous, missing table entries are misses, and a `Native` surface absent
/// from the table falls back to the recorded index.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	let Dictionary = Dir.join("Dictionary.json");

	let mut Dictionary_Value =
		JSON::Read::Fn(&Dictionary).expect("dictionary parses");

	Dictionary_Value
		.get_mut("surfaces")
		.and_then(Value::as_array_mut)
		.expect("dictionary surfaces")
		.extend([json!("S"), json!("T")]);

	JSON::Write::Fn(&Dictionary, &Dictionary_Value).expect("write dictionary");

	crate::Support::Surfaces::Write_Surfaces::Fn(&Dir, &[("S", "Native"), ("T", "Native")]);

	crate::Support::Surfaces::Write_Native::Fn(
		&Dir,
		&[
			("S", "pure", "a", "r1"),
			("S", "pure", "b", "r1"),
			("S", "pure", "b", "r2"),
		],
	);

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,
		&vec![
			crate::Support::Events::Event_Sample::Fn("S", false, "a", "r1"),
			crate::Support::Events::Event_Sample::Fn("S", false, "a", "other"),
			crate::Support::Events::Event_Sample::Fn("S", false, "b", "r1"),
			crate::Support::Events::Event_Sample::Fn("S", false, "c", "r"),
			crate::Support::Events::Event_Sample::Fn("T", false, "x", "y"),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("parity");

	assert!(Value.get("replay").is_none(), "Parity.json must not carry replay");

	let Replay =
		JSON::Read::Fn(&Dir.join("Replay.json")).expect("Replay.json parses");

	assert_eq!(Replay.pointer("/counts/args").and_then(Value::as_u64), Some(5));

	assert_eq!(
		Replay.pointer("/counts/match").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Replay.pointer("/counts/mismatch").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Replay.pointer("/counts/skipped").and_then(Value::as_u64),
		Some(0)
	);

	let Diffs =
		Replay.get("diffs").and_then(Value::as_array).expect("diffs array");

	let Replayed:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Replayed").and_then(Value::as_str).expect("replayed text")
		})
		.collect();

	assert_eq!(Replayed, vec!["r1", "Err:Native_Ambiguous", "Err:Native_Miss"]);
}
