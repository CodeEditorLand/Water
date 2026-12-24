//! # Reverse::Test::Reverse::Normalize::Prefers_Schema_Symbols_Over_Dictionary_Surfaces: Prefers_Schema_Symbols_Over_Dictionary_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Normalize::Prefers_Schema_Symbols_Over_Dictionary_Surfaces` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts schema symbols win over dictionary surfaces and full-path aliases
/// are reported separately.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Harness::Fn(
		&Dir,
		&[
			"VSCodeAPI/languages/registerHoverProvider",
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/fetchTasksExtra",
		],
	);

	let Value = Reverse::Fn::Fn(&Dir).expect("reverse");

	// The dictionary's `VSCodeAPI/languages/registerHoverProvider` aliases the
	// schema callable method registerHoverProvider and is excluded from
	// declared (schema 5 + dictionary distinct 2 = 7), reported as an alias.
	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(7));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "schema_observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unmatched"), Some(1));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),
		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unmatched"),
		vec!["VSCodeAPI/tasks/fetchTasksExtra"]
	);

	// The schema artifact reflects the schema-scoped observed status even
	// though the full path is also a dictionary surface.
	assert_eq!(
		Code::Const::Fn(
			&std::fs::read_to_string(
				Dir.join("Reverse/Mountain/Generated/registerHoverProvider.rs")
			)
			.expect("hover stub"),
			"STATUS"
		)
		.as_deref(),
		Some("observed")
	);

	let Schema = Declared::Fn(&crate::Support::Fixture::Model::Fn());

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Preferred::Fn(
			"VSCodeAPI/languages/registerHoverProvider",
			&Schema,
			&Dictionary
		),
		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Preferred::Fn("VSCodeAPI/tasks/fetchTasks", &Schema, &Dictionary),
		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Preferred::Fn("Other/fetchTasks", &Schema, &Dictionary),
		Some("fetchTasks".to_string())
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::{Code, JSON};

use ::Reverse::{
	Identity::{
		Aliases,
		Callable,
		Declared,
		Gate,
		Normalize,
		Preferred,
		Status,
		Symbols,
		Union,
	},
	Reverse,
};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
