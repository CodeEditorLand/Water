//! # Coverage::Test::Coverage::Route::Policy_Missing_Fails_Route_Check: Policy_Missing_Fails_Route_Check
//!
//! ## Contract
//!
//! - Leaf `Route::Policy_Missing_Fails_Route_Check` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that a route-declared surface without a Policy row is reported in
/// `route/policyMissing` and fails `Coverage::Coverage::Gate::Check::Fn` with a
/// sample.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Text::Write_Closed_Route::Fn(&Dir);

	crate::Support::Fixture::Write_Policy::Fn(
		&Dir,

		&["VSCodeAPI/tasks/fetchTasks", "VSCodeAPI/tasks/registerTaskProvider"],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value
			.pointer("/route/counts/policyMissing")
			.and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/policyMissing"),

		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	let Error =
		Coverage::Gate::Check::Fn(&Dir).expect_err("policy missing gate");

	assert!(Error.contains("policyMissing 1"), "unexpected error: {Error}");

	assert!(
		Error.contains("VSCodeAPI/languages/registerHoverProvider"),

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
