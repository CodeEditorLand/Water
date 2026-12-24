//! # Parity::Test::Parity::Support::Model::Write_Dictionary: Write_Dictionary

//! ## Contract
//!
//! - Leaf `Support::Model::Write_Dictionary` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Writes `<Dir>/Dictionary.json` with exact surfaces (one duplicate to prove
/// deduplication).
pub fn Fn(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");
}
