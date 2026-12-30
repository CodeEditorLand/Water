//! # Coverage::Test::Coverage::Route::Refuses_Malformed_Policy_Surfaces: Refuses_Malformed_Policy_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Route::Refuses_Malformed_Policy_Surfaces` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that a `Policy.json` whose `surfaces` field is missing or not an
/// array is refused instead of being treated as an empty policy.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({ "surfaces": "none" }))
		.expect("write wrong-typed Policy.json");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("wrong-typed policy surfaces");

	assert!(
		Error.contains("Policy.json") && Error.contains("`surfaces`"),

		"unexpected error: {Error}"
	);

	JSON::Write::Fn(&Dir.join("Policy.json"), &json!({}))
		.expect("write Policy.json without surfaces");

	let Error = Coverage::Fn(&Dir, &Root.path().join("Missing"))
		.expect_err("missing policy surfaces");

	assert!(
		Error.contains("Policy.json") && Error.contains("`surfaces`"),

		"unexpected error: {Error}"
	);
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
