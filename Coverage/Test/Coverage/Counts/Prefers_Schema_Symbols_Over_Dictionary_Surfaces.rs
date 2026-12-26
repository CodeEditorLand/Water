//! # Coverage::Test::Coverage::Counts::Prefers_Schema_Symbols_Over_Dictionary_Surfaces: Prefers_Schema_Symbols_Over_Dictionary_Surfaces
//!
//! ## Contract
//!
//! - Leaf `Counts::Prefers_Schema_Symbols_Over_Dictionary_Surfaces` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks schema-first normalization and the separate schema/dictionary
/// observed counts.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),

		&json!({
			"surfaces": [
				"VSCodeAPI/languages/registerHoverProvider",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Model::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events::Fn(
		&Dir,

		&[
			"VSCodeAPI/languages/registerHoverProvider",

			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/fetchTasksExtra",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),

		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/schemaDeclared").and_then(|Item| Item.as_u64()),

		Some(4)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryDeclared")
			.and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/emitted").and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/schemaObserved").and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryObserved")
			.and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/unmatched").and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),

		Some(4)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),

		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unmatched"),

		vec!["VSCodeAPI/tasks/fetchTasksExtra"]
	);

	let Schema:BBTreeSet<String> =
		BBTreeSet::from(["registerHoverProvider".to_string()]);

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),

		"VSCodeAPI/tasks/fetchTasks".to_string(),

		"fetchTasks".to_string(),
	]);

	assert_eq!(
		Coverage::Port::Normalize_Preferred::Fn(
			"VSCodeAPI/languages/registerHoverProvider",

			&Schema,

			&Dictionary
		),

		Some("registerHoverProvider".to_string())
	);

	assert_eq!(
		Coverage::Port::Normalize_Preferred::Fn(
			"VSCodeAPI/tasks/fetchTasks",

			&Schema,

			&Dictionary
		),

		Some("VSCodeAPI/tasks/fetchTasks".to_string())
	);

	assert_eq!(
		Coverage::Port::Normalize_Preferred::Fn(
			"Other/fetchTasks",

			&Schema,

			&Dictionary
		),

		Some("fetchTasks".to_string())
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
