//! # Coverage::Test::Coverage::Support::Fixture::Write_Policy: Write_Policy

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Policy` of `Coverage::Test::Coverage`; the
//!   parent router contract applies.

/// Writes `<Dir>/Policy.json` rows with `Surface` names.
pub fn Fn(Dir:&Path, Surfaces:&[&str]) {

	let Rows:Vec<serde_json::Value> = Surfaces
		.iter()
		.map(|Surface| {
			json!({
				"Effect": "Read",
				"Skip": false,
				"Strategy": "Fuzz",
				"Surface": Surface
			})
		})
		.collect();

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": Rows }))
		.expect("write Policy.json");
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
