//! # Parity::Test::Parity::Replay::Replay_Handles_Native_Miss_And_Ambiguity: Replay_Handles_Native_Miss_And_Ambiguity
//!
//! ## Contract
//!
//! - Leaf `Replay::Replay_Handles_Native_Miss_And_Ambiguity` of `Parity::Test::Parity`; the parent router contract applies.

/// Proves `Native` replays to `Native_Ambiguous` on conflicting recorded
/// results for one `Args` and `Native_Miss` when no non-error result exists.
#[test]
fn Fn() {
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Surfaces::Write_Surfaces::Fn(&Dir, &[("S", "Native")]);

	let mut Events:BBTreeMap<String, Vec<Record::Struct>> = BBTreeMap::new();

	Events.insert(
		"S".to_string(),
		vec![
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:2,
				Error:false,
				Flow:String::new(),
				Args:"a".to_string(),
				Result:"r1".to_string(),
			},
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:2,
				Error:false,
				Flow:String::new(),
				Args:"a".to_string(),
				Result:"r2".to_string(),
			},
			Record::Struct {
				ArgsBytes:1,
				ResultBytes:0,
				Error:false,
				Flow:String::new(),
				Args:"c".to_string(),
				Result:String::new(),
			},
		],
	);

	let Value = Replay::Fn::Fn(&Dir, &Events).expect("replay");

	assert_eq!(
		Value.get("basis").and_then(Value::as_str),
		Some("recorded_samples_vs_generated_native_table")
	);

	assert_eq!(Value.pointer("/counts/args").and_then(Value::as_u64), Some(3));

	assert_eq!(Value.pointer("/counts/match").and_then(Value::as_u64), Some(0));

	assert_eq!(
		Value.pointer("/counts/mismatch").and_then(Value::as_u64),
		Some(3)
	);

	assert_eq!(
		Value.pointer("/counts/skipped").and_then(Value::as_u64),
		Some(0)
	);

	let Diffs =
		Value.get("diffs").and_then(Value::as_array).expect("diffs array");

	let Replayed:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Replayed").and_then(Value::as_str).expect("replayed text")
		})
		.collect();

	assert_eq!(
		Replayed,
		vec!["Err:Native_Ambiguous", "Err:Native_Ambiguous", "Err:Native_Miss"]
	);

	let Classes:Vec<&str> = Diffs
		.iter()
		.map(|Item| {
			Item.get("Class").and_then(Value::as_str).expect("diff class")
		})
		.collect();

	assert_eq!(
		Classes,
		vec!["Native_Ambiguous", "Native_Ambiguous", "Native_Miss"]
	);

	assert_eq!(
		Value.pointer("/counts/expected").and_then(Value::as_u64),
		Some(0)
	);

	assert_eq!(
		Value.pointer("/classes/Native_Ambiguous").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Value.pointer("/classes/Native_Miss").and_then(Value::as_u64),
		Some(1)
	);

	use bbtree::unsync::BBTreeMap;
	use ::Parity::Parity::{Record, Replay};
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
