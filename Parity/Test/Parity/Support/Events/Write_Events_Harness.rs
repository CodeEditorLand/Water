//! # Parity::Test::Parity::Support::Events::Write_Events_Harness: Write_Events_Harness

//! ## Contract
//!
//! - Leaf `Support::Events::Write_Events_Harness` of `Parity::Test::Parity`; the parent router contract applies.

/// Writes `<Dir>/Harness/Events.json` in the drained shape
/// `{events, drained, targets}`.
pub fn Fn(Dir:&Path, Items:&[Value]) {
	let Path = Dir.join("Harness").join("Events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&Path,
		&json!({
			"drained": [{ "events": Items, "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness Events.json");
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
