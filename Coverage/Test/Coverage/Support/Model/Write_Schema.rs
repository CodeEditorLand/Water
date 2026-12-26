//! # Coverage::Test::Coverage::Support::Model::Write_Schema: Write_Schema

//! ## Contract
//!
//! - Leaf `Support::Model::Write_Schema` of `Coverage::Test::Coverage`; the
//!   parent router contract applies.

/// Writes a typed `Schema.json` into `Dir`.
pub fn Fn(Dir:&Path) {

	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write::Fn(
		&Dir.join("Schema.json"),

		&crate::Support::Model::Model::Fn(),
	)
	.expect("write Schema.json");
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
