//! # Core::Test::Surface::Schema::Normalize_Is_Exact_And_Schema_First: Normalize_Is_Exact_And_Schema_First
//!
//! ## Contract
//!
//! - Leaf `Schema::Normalize_Is_Exact_And_Schema_First` of
//!   `Core::Test::Surface`; the parent router contract applies.

/// Checks exact normalization, schema-first preference and unmatched `None`.
#[test]
fn Fn() {

	let Schema:BBTreeSet<String> =
		BBTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),

		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Surface::Name::Normalize_Preferred::Fn(
			"VSCodeAPI/languages/registerHoverProvider",

			&Schema,

			&Dictionary
		),

		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Surface::Name::Normalize_Preferred::Fn(
			"VSCodeAPI/tasks/fetchTasks",

			&Schema,

			&Dictionary
		),

		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Surface::Name::Normalize_Preferred::Fn(
			"Other/fetchTasks",

			&Schema,

			&Dictionary
		),

		Some("fetchTasks".to_string())
	);

	assert_eq!(
		Surface::Name::Normalize::Fn(
			"VSCodeAPI/languages/registerhoverprovider",

			&Schema
		),

		None
	);

	assert_eq!(
		Surface::Name::Normalize::Fn(
			"VSCodeAPI/languages/registerHoverProviderExtra",

			&Schema
		),

		None
	);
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
