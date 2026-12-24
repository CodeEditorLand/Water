//! # Flow::Test::Flow::Fixpoint::Changed_Digest_Tracks_Policy_Changes: Changed_Digest_Tracks_Policy_Changes
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Changed_Digest_Tracks_Policy_Changes` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves `Policy.json` enters the digest: rewriting it changes the pass digest
/// and the last pass digest matches the current directory.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let First = Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("first flow");

	let First_Digest = First
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("first digest")
		.to_string();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": [] }))
		.expect("write Policy.json");

	let Second = Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("second flow");

	let Second_Digest = Second
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("second digest")
		.to_string();

	assert_ne!(
		First_Digest, Second_Digest,
		"Policy.json must enter the digest"
	);

	assert_eq!(
		Second.get("stable").and_then(Value::as_bool),
		Some(true),
		"policy-bearing flow still reaches a fixpoint"
	);

	JSON::Write::Fn(
		&Dir.join("Policy.json"),
		&json!({ "surfaces": [{ "Surface": "VSCodeAPI/tasks/fetchTasks" }] }),
	)
	.expect("rewrite Policy.json");

	let Third = Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("third flow");

	let Third_Digest = Third
		.pointer("/passes/0/digest")
		.and_then(Value::as_str)
		.expect("third digest");

	assert_ne!(
		Second_Digest, Third_Digest,
		"changed policy must change digest"
	);

	assert_eq!(
		Third_Digest,
		Flow::Digest::Digest_Fn::Fn(&Dir).expect("digest"),
		"last pass digest must match the current directory"
	);
}
