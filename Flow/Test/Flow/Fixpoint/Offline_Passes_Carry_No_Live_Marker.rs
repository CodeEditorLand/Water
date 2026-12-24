//! # Flow::Test::Flow::Fixpoint::Offline_Passes_Carry_No_Live_Marker: Offline_Passes_Carry_No_Live_Marker
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Offline_Passes_Carry_No_Live_Marker` of `Flow::Test::Flow`; the parent router contract applies.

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

/// Proves no pass record carries a `live` marker.
#[test]
fn Fn() {
	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("flow");

	for Item in
		Value.get("passes").and_then(Value::as_array).expect("passes array")
	{
		assert!(
			Item.get("live").is_none(),
			"offline pass must not carry a live marker: {Item}"
		);
	}
}
