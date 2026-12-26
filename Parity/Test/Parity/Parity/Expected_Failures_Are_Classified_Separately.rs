//! # Parity::Test::Parity::Parity::Expected_Failures_Are_Classified_Separately: Expected_Failures_Are_Classified_Separately
//!
//! ## Contract
//!
//! - Leaf `Parity::Expected_Failures_Are_Classified_Separately` of
//!   `Parity::Test::Parity`; the parent router contract applies.

/// Proves expected fuzz/ui/synthetic failure flows classify as `expected`,
/// while real errors with ok flows and conflicting duplicate `ResultBytes`
/// classify as `mismatch`.
#[test]
fn Fn() {

	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&vec![
			// Expected probe failures: fuzz/ui/synthetic fail flows.
			crate::Support::Events::Event_Flow::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				4,

				0,

				true,

				"fuzz/fail",
			),

			crate::Support::Events::Event_Flow::Fn(
				"setNotebookTypeResolver",

				2,

				0,

				true,

				"ui/fail",
			),

			crate::Support::Events::Event_Flow::Fn(
				"VSCodeAPI/tasks/fetchTasks",

				3,

				0,

				true,

				"synthetic/fail",
			),

			// Expected failure alongside a successful call still counts
			// expected.
			crate::Support::Events::Event_Flow::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				1,

				0,

				true,

				"fuzz/fail",
			),

			crate::Support::Events::Event_Flow::Fn(
				"VSCodeAPI/tasks/registerTaskProvider",

				1,

				0,

				false,

				"fuzz/ok",
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("expected parity");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "expected"), Some(4));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "mismatch"), Some(0));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/expected"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",

			"registerHoverProvider",

			"setNotebookTypeResolver"
		]
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/mismatch").is_empty());

	// Real error with an ok flow is a mismatch; duplicate conflicting
	// ResultBytes is a mismatch even with an ok flow.
	let Root = crate::Support::Model::Fixture::Fn();

	let Dir = Root.path().join("Water");

	crate::Support::Events::Write_Events_Harness::Fn(
		&Dir,

		&vec![
			crate::Support::Events::Event_Flow::Fn(
				"VSCodeAPI/languages/registerHoverProvider",

				4,

				0,

				true,

				"flow",
			),

			crate::Support::Events::Event_Flow::Fn(
				"setNotebookTypeResolver",

				2,

				4,

				false,

				"flow",
			),

			crate::Support::Events::Event_Flow::Fn(
				"setNotebookTypeResolver",

				2,

				8,

				false,

				"flow",
			),
		],
	);

	let Value = Parity::Fn::Fn::Fn(&Dir).expect("real mismatch parity");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "match"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "expected"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "mismatch"), Some(2));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/mismatch"),

		vec!["registerHoverProvider", "setNotebookTypeResolver"]
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Parity::Parity;

use Hosted::JSON;

use Schema::Schema::Shape::{
	Field::Struct as Field,
	Interface::Struct as Interface,
	Method::Struct as Method,
	Method_Param::Struct as Method_Param,
	Model::Struct as Model,
};
