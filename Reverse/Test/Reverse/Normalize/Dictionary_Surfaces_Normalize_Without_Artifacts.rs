//! # Reverse::Test::Reverse::Normalize::Dictionary_Surfaces_Normalize_Without_Artifacts: Dictionary_Surfaces_Normalize_Without_Artifacts
//!
//! ## Contract
//!
//! - Leaf `Normalize::Dictionary_Surfaces_Normalize_Without_Artifacts` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Asserts dictionary-only surfaces normalize and are counted but emit no
/// stub.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Harness::Fn(
		&Dir,
		&[
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"VSCodeAPI/languages/registerHoverProvider",
			"Node/fs/readFileSync",
		],
	);

	let Value = Reverse::Fn::Fn(&Dir).expect("reverse");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(7));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(3));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "schema_observed"), Some(1));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_only"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unmatched"), Some(1));

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider",
			"registerHoverProvider"
		]
	);

	assert_eq!(crate::Support::Text::Strings::Fn(&Value, "/unmatched"), vec!["Node/fs/readFileSync"]);

	// Dictionary-only surfaces normalize but never become stubs.
	for Name in
		["VSCodeAPI/tasks/fetchTasks", "VSCodeAPI/tasks/registerTaskProvider"]
	{
		assert!(
			!Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Name}.rs"))
				.is_file(),
			"dictionary-only surface emitted an artifact: {Name}"
		);
	}
}
