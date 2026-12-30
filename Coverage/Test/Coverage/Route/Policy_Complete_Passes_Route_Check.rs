//! # Coverage::Test::Coverage::Route::Policy_Complete_Passes_Route_Check: Policy_Complete_Passes_Route_Check
//!
//! ## Contract
//!
//! - Leaf `Route::Policy_Complete_Passes_Route_Check` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that Policy rows for every route-declared surface yield
/// `policyMissing == 0` and pass `Coverage::Coverage::Gate::Check::Fn`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Text::Write_Closed_Route::Fn(&Dir);

	crate::Support::Fixture::Write_Policy::Fn(
		&Dir,

		&[
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value
			.pointer("/route/counts/policyMissing")
			.and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert!(
		crate::Support::Text::Strings::Fn(&Value, "/route/policyMissing")
			.is_empty()
	);

	let Detail = Coverage::Gate::Check::Fn(&Dir).expect("policy complete gate");

	assert!(
		Detail.contains("gap 0 policyMissing 0 unmatched 0"),

		"unexpected detail: {Detail}"
	);

	// A ledger that omits a route partition field must be refused, never
	// treated as an empty gap list that passes the hard gate.
	let Ledger = Dir.join("Coverage.json");

	std::fs::write(
		&Ledger,

		r#"{"route":{"gap":[],"policyMissing":[]},"unmatched":[]}"#,
	)
	.expect("write incomplete ledger");

	let Error = Coverage::Gate::Check::Fn(&Dir)
		.expect_err("missing route/gap must be refused");

	assert!(
		Error.contains("Coverage_Invalid:") && Error.contains("/route/gap"),

		"unexpected incomplete-ledger error: {Error}"
	);

	std::fs::write(
		&Ledger,

		r#"{"route":{"gap":"none","policyMissing":[],"counts":{}},"unmatched":[]}"#,
	)
	.expect("write wrong-typed ledger");

	let Error = Coverage::Gate::Check::Fn(&Dir)
		.expect_err("non-array route/gap must be refused");

	assert!(
		Error.contains("Coverage_Invalid:") && Error.contains("/route/gap"),

		"unexpected wrong-typed-ledger error: {Error}"
	);

	std::fs::write(
		&Ledger,

		r#"{"route":{"gap":[],"policyMissing":[],"counts":{}}}"#,
	)
	.expect("write ledger without unmatched");

	let Error = Coverage::Gate::Check::Fn(&Dir)
		.expect_err("missing unmatched must be refused");

	assert!(
		Error.contains("Coverage_Invalid:") && Error.contains("/unmatched"),

		"unexpected missing-unmatched error: {Error}"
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
