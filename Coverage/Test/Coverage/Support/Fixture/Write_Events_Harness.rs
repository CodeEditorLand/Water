//! # Coverage::Test::Coverage::Support::Fixture::Write_Events_Harness: Write_Events_Harness

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Events_Harness` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Writes `<Dir>/Harness/Events.json` in the drained shape
/// `{events, drained, targets}`.
pub fn Fn(Dir:&Path, Ports:&[&str]) {

	let Items:Vec<serde_json::Value> = Ports
		.iter()
		.map(|Port| {
			json!({
				"ArgsBytes": 0,
				"DurationMS": 0,
				"Error": false,
				"Flow": "flow",
				"Port": Port,
				"ResultBytes": 0,
				"Stack": [Port]
			})
		})
		.collect();

	let Path = Dir.join("Harness").join("Events.json");

	std::fs::create_dir_all(Path.parent().expect("harness parent"))
		.expect("create harness dir");

	JSON::Write::Fn(
		&Path,

		&json!({
			"drained": [{ "events": Items.clone(), "target": "ws://127.0.0.1:9231/test" }],
			"events": Items,
			"targets": ["ws://127.0.0.1:9231/test"]
		}),
	)
	.expect("write Harness Events.json");
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use tempfile::TempDir;

use Coverage::Coverage;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
