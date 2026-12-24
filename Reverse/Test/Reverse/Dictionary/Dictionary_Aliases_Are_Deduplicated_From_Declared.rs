//! # Reverse::Test::Reverse::Dictionary::Dictionary_Aliases_Are_Deduplicated_From_Declared: Dictionary_Aliases_Are_Deduplicated_From_Declared
//!
//! ## Contract
//!
//! - Leaf `Dictionary::Dictionary_Aliases_Are_Deduplicated_From_Declared` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts callable-method aliases are excluded from the union while
/// field-named dictionary paths stay distinct.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	JSON::Write::Fn(
		&Dir.join("Dictionary.json"),
		&json!({
			"surfaces": [
				// Alias of schema callable method registerHoverProvider.
				"VSCodeAPI/languages/registerHoverProvider",
				// Final segment names an interface field, not a callable
				// method: a distinct dictionary surface, not an alias.
				"VSCodeAPI/languages/hoverProvider",
				"VSCodeAPI/tasks/fetchTasks",
				"VSCodeAPI/tasks/fetchTasks"
			]
		}),
	)
	.expect("write Dictionary.json");

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Root::Fn(&Dir, &["VSCodeAPI/languages/registerHoverProvider"]);

	let Value = Reverse::Fn::Fn(&Dir).expect("reverse");

	// Schema declared (5 incl. fields) + distinct dictionary surfaces (2:
	// hoverProvider path, fetchTasks) = 7; the alias is reported separately.
	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(7));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_only"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_observed"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "schema_observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(1));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/aliases"),
		vec!["VSCodeAPI/languages/registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/dictionary_only"),
		vec!["VSCodeAPI/languages/hoverProvider", "VSCodeAPI/tasks/fetchTasks"]
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Value, "/observed"), vec!["registerHoverProvider"]);

	let Schema = Declared::Fn(&crate::Support::Fixture::Model::Fn());

	let Dictionary:BBTreeSet<String> = BBTreeSet::from([
		"VSCodeAPI/languages/registerHoverProvider".to_string(),
		"VSCodeAPI/languages/hoverProvider".to_string(),
		"VSCodeAPI/tasks/fetchTasks".to_string(),
	]);

	assert_eq!(
		Aliases::Fn(&crate::Support::Fixture::Model::Fn(), &Dictionary),
		BBTreeSet::from([
			"VSCodeAPI/languages/registerHoverProvider".to_string()
		])
	);

	let Union = Union::Fn(&crate::Support::Fixture::Model::Fn(), &Dictionary);

	assert_eq!(Union.len(), 7);

	assert!(!Union.contains("VSCodeAPI/languages/registerHoverProvider"));

	assert!(Union.contains("VSCodeAPI/languages/hoverProvider"));

	assert_eq!(Schema.len(), 5);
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
