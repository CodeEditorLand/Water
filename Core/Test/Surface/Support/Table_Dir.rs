//! # Core::Test::Surface::Support::Table_Dir: Table_Dir

//! ## Contract
//!
//! - Leaf `Support::Table_Dir` of `Core::Test::Surface`; the parent router
//!   contract applies.

/// Writes `Schema.json` and `Dictionary.json` for the shared table tests.
pub fn Fn(Dictionary:&BBTreeSet<String>) -> tempfile::TempDir {

	let Dir = tempfile::tempdir().expect("temp dir");

	Hosted::JSON::Write::Fn(
		&Dir.path().join("Schema.json"),

		&crate::Support::Model::Fn(),
	)
	.expect("write Schema.json");

	let Surfaces:Vec<String> = Dictionary.iter().cloned().collect();

	Hosted::JSON::Write::Fn(
		&Dir.path().join("Dictionary.json"),

		&json!({ "surfaces": Surfaces }),
	)
	.expect("write Dictionary.json");

	Dir
}

use bbtree::unsync::BBTreeSet;

use serde_json::json;

use Core::{
	Input,
	Join,
	Surface::{self, Identity::Kind},
};

use Schema::Schema::{
	API,
	Shape::{
		Field::Struct as Field,
		Interface::Struct as Interface,
		Method::Struct as Method,
		Model::Struct as Model,
	},
};
