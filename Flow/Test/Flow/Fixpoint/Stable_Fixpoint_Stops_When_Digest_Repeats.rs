//! # Flow::Test::Flow::Fixpoint::Stable_Fixpoint_Stops_When_Digest_Repeats: Stable_Fixpoint_Stops_When_Digest_Repeats
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Stable_Fixpoint_Stops_When_Digest_Repeats` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Proves a stable fixpoint stops on the second pass with two identical
/// digests and writes `Flow.json` equal to the returned value.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Flow::Entry::Fn::Fn(&Editor, &Dir, 5).expect("flow");

	assert_eq!(Value.get("stable").and_then(Value::as_bool), Some(true));

	assert_eq!(Value.get("maxPasses").and_then(Value::as_u64), Some(5));

	let Passes =
		Value.get("passes").and_then(Value::as_array).expect("passes array");

	assert_eq!(Passes.len(), 2, "stable fixpoint must stop on the second pass");

	assert_eq!(Passes[0].get("pass").and_then(Value::as_u64), Some(1));

	assert_eq!(Passes[1].get("pass").and_then(Value::as_u64), Some(2));

	let First =
		Passes[0].get("digest").and_then(Value::as_str).expect("digest 1");

	assert_eq!(
		First,
		Passes[1].get("digest").and_then(Value::as_str).expect("digest 2")
	);

	assert_eq!(First.len(), 64);

	assert_eq!(Flow::Digest::Digest_Fn::Fn(&Dir).expect("digest"), First);

	assert_eq!(
		Passes[1].pointer("/coverage/declared").and_then(Value::as_u64),
		Some(30)
	);

	assert_eq!(
		Passes[1].pointer("/coverage/observed").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Passes[1].pointer("/parity/match").and_then(Value::as_u64),
		Some(2)
	);

	assert_eq!(
		Passes[1].pointer("/parity/mismatch").and_then(Value::as_u64),
		Some(0)
	);

	assert_eq!(
		Passes[1].pointer("/parity/unexercised").and_then(Value::as_u64),
		Some(13)
	);

	for Key in ["declared", "observed", "gap"] {
		assert!(
			Passes[0].pointer(&format!("/coverage/{Key}")).is_some(),
			"missing coverage.{Key}"
		);
	}

	for Key in ["match", "mismatch", "expected", "unexercised"] {
		assert!(
			Passes[0].pointer(&format!("/parity/{Key}")).is_some(),
			"missing parity.{Key}"
		);
	}

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Flow.json")).expect("Flow.json parses"),
		Value
	);

	assert!(
		Dir.join("Mountain/Configuration/Generated/Water/Surfaces.rs")
			.is_file()
	);
}
