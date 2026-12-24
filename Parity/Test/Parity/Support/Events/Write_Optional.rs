//! # Parity::Test::Parity::Support::Events::Write_Optional: Write_Optional

//! ## Contract
//!
//! - Leaf `Support::Events::Write_Optional` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Writes the optional map, reverse and coverage files.
pub fn Fn(Dir:&Path) {
	let Map = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(Map.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&Map, &json!({ "files": [], "route": "Mountain" }))
		.expect("write map");

	JSON::Write::Fn(&Dir.join("Reverse.json"), &json!({ "counts": {} }))
		.expect("write Reverse.json");

	JSON::Write::Fn(&Dir.join("Coverage.json"), &json!({ "counts": {} }))
		.expect("write Coverage.json");
}
