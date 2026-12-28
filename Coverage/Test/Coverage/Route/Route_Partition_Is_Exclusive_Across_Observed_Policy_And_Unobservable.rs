//! # Coverage::Test::Coverage::Route::Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable: Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable
//!
//! ## Contract
//!
//! - Leaf `Route::Route_Partition_Is_Exclusive_Across_Observed_Policy_And_Unobservable`
//!   of `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that a surface present in several evidence files is classified into
/// exactly one route bucket, with observed winning over policySkipped and
/// unobservable, and that the closed partition still passes the route gate.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),

		&json!({
			"surfaces": [
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/registerTaskProvider",
				"VSCodeAPI/tasks/policyOnly",
				"VSCodeAPI/tasks/unobservableOnly"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Fixture::Write_Events::Fn(
		&Dir,

		&[
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/registerTaskProvider",
		],
	);

	JSON::Write::Fn(
		&Dir.join("Policy.json"),

		&json!({
			"surfaces": [
				{
					"Effect": "External",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/tasks/fetchTasks"
				},
				{
					"Effect": "Read",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/tasks/registerTaskProvider"
				},
				{
					"Effect": "External",
					"Skip": true,
					"Strategy": "Skip",
					"Surface": "VSCodeAPI/tasks/policyOnly"
				},
				{
					"Effect": "Read",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/tasks/unobservableOnly"
				},
				{
					"Effect": "Read",
					"Skip": false,
					"Strategy": "Fuzz",
					"Surface": "VSCodeAPI/languages/registerHoverProvider"
				}
			]
		}),
	)
	.expect("write Policy.json");

	crate::Support::Fixture::Write_Unobservable::Fn(
		&Dir,

		&[
			("VSCodeAPI/tasks/fetchTasks", "observed witness"),

			("VSCodeAPI/tasks/unobservableOnly", "unobservable witness"),
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/declared"),

		vec![
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/policyOnly",

			"VSCodeAPI/tasks/registerTaskProvider",

			"VSCodeAPI/tasks/unobservableOnly"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/observed"),

		vec![
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/policySkipped"),

		vec!["VSCodeAPI/tasks/policyOnly"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/route/unobservable"),

		vec!["VSCodeAPI/tasks/unobservableOnly"]
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/route/gap").is_empty());

	for (Pointer, Count) in [
		("/route/counts/declared", 5),

		("/route/counts/observed", 3),

		("/route/counts/policySkipped", 1),

		("/route/counts/unobservable", 1),

		("/route/counts/control", 0),

		("/route/counts/gap", 0),

		("/route/counts/policyMissing", 0),
	] {
		assert_eq!(
			Value.pointer(Pointer).and_then(|Item| Item.as_u64()),

			Some(Count),

			"{Pointer}"
		);
	}

	let Detail =
		Coverage::Gate::Check::Fn(&Dir).expect("closed exclusive partition");

	assert!(
		Detail.contains("gap 0 policyMissing 0 unmatched 0"),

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
