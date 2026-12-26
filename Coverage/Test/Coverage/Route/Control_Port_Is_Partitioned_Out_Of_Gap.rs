//! # Coverage::Test::Coverage::Route::Control_Port_Is_Partitioned_Out_Of_Gap: Control_Port_Is_Partitioned_Out_Of_Gap
//!
//! ## Contract
//!
//! - Leaf `Route::Control_Port_Is_Partitioned_Out_Of_Gap` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that `CDP/switch` is classified as a control surface: it is reported
/// under `control`, never enters `unmatched` or the route gap, and `Check`
/// still passes with a closed route partition.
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

	crate::Support::Fixture::Write_Events::Fn(
		&Dir,

		&[
			"CDP/switch",

			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/control"),

		vec!["CDP/switch"]
	);

	assert_eq!(
		Value.pointer("/route/counts/control").and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		Value.pointer("/route/counts/gap").and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert_eq!(
		Value.pointer("/route/counts/unmatched").and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/route/gap").is_empty());

	assert!(crate::Support::Text::Strings::Fn(&Value, "/unmatched").is_empty());

	assert!(
		crate::Support::Text::Strings::Fn(&Value, "/observed")
			.iter()
			.all(|Item| Item.as_str() != "CDP/switch")
	);

	let Detail =
		Coverage::Gate::Check::Fn(&Dir).expect("control partition gate");

	assert!(
		Detail.contains("control 1") && Detail.contains("gap 0"),

		"unexpected detail: {Detail}"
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
