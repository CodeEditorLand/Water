//! # Flow::Test::Flow::Fixpoint::Max_Passes_Caps_Without_Stable: Max_Passes_Caps_Without_Stable
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Max_Passes_Caps_Without_Stable` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves a one-pass cap ends with `stable: false` and zero passes is refused
/// with `MaxPasses_Must_Be_Positive`.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Flow::Entry::Fn::Fn(&Editor, &Dir, 1).expect("flow");

	assert_eq!(Value.get("stable").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("maxPasses").and_then(Value::as_u64), Some(1));

	assert_eq!(
		Value.get("passes").and_then(Value::as_array).map(Vec::len),
		Some(1)
	);

	let Error =
		Flow::Entry::Fn::Fn(&Editor, &Dir, 0).expect_err("zero passes must refuse");

	assert!(Error.contains("MaxPasses_Must_Be_Positive"), "{Error}");
}
