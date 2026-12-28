//! # Flow::Test::Flow::Fixpoint::Max_Passes_Caps_Without_Stable: Max_Passes_Caps_Without_Stable
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Max_Passes_Caps_Without_Stable` of `Flow::Test::Flow`; the
//!   parent router contract applies.

/// Proves a one-pass cap ends with `stable: false` and zero passes is refused
/// with `MaxPasses_Must_Be_Positive`.
#[test]
fn Fn() {

	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Flow::Flow::Entry::Fn::Fn(&Editor, &Dir, 1).expect("flow");

	assert_eq!(Value.get("stable").and_then(Value::as_bool), Some(false));

	assert_eq!(Value.get("maxPasses").and_then(Value::as_u64), Some(1));

	assert_eq!(
		Value.get("passes").and_then(Value::as_array).map(Vec::len),

		Some(1)
	);

	let Error = Flow::Flow::Entry::Fn::Fn(&Editor, &Dir, 0)
		.expect_err("zero passes must refuse");

	assert!(Error.contains("MaxPasses_Must_Be_Positive"), "{Error}");
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use Flow::Selfcheck;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
