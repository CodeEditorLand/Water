//! # Flow::Test::Flow::Fixpoint::Offline_Passes_Carry_No_Live_Marker: Offline_Passes_Carry_No_Live_Marker
//!
//! ## Contract
//!
//! - Leaf `Fixpoint::Offline_Passes_Carry_No_Live_Marker` of
//!   `Flow::Test::Flow`; the parent router contract applies.

/// Proves no pass record carries a `live` marker.
#[test]
fn Fn() {

	let (_Root, Editor, Dir) = crate::Support::Tree::Fn();

	let Value = Flow::Flow::Entry::Fn::Fn(&Editor, &Dir, 3).expect("flow");

	for Item in
		Value.get("passes").and_then(Value::as_array).expect("passes array")

	{
		assert!(
			Item.get("live").is_none(),

			"offline pass must not carry a live marker: {Item}"
		);
	}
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
