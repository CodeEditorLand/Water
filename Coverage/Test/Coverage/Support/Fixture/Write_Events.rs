//! # Coverage::Test::Coverage::Support::Fixture::Write_Events: Write_Events

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Events` of `Coverage::Test::Coverage`; the
//!   parent router contract applies.

/// Writes a plain events JSON array with `Port` keys.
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

	JSON::Write::Fn(&Dir.join("Events.json"), &json!(Items))
		.expect("write Events.json");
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
