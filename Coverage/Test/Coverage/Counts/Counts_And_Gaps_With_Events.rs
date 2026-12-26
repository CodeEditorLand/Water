//! # Coverage::Test::Coverage::Counts::Counts_And_Gaps_With_Events: Counts_And_Gaps_With_Events
//!
//! ## Contract
//!
//! - Leaf `Counts::Counts_And_Gaps_With_Events` of `Coverage::Test::Coverage`;
//!   the parent router contract applies.

/// Checks counts, gap lists, sorted output and the written `Coverage.json`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Generated::Fn(&Dir);

	crate::Support::Fixture::Write_Events::Fn(
		&Dir,

		&["completionProvider", "VSCodeAPI/languages/registerHoverProvider"],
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

		Some(4)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value.pointer("/counts/schemaObserved").and_then(|Item| Item.as_u64()),

		Some(2)
	);

	assert_eq!(
		Value
			.pointer("/counts/dictionaryObserved")
			.and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/unmatched").and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),

		Some(3)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/declared"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",

			"completionProvider",

			"hoverProvider",

			"registerHoverProvider",

			"setNotebookTypeResolver"
		]
	);

	// Fuzzy/none map rows and the ungenerated completion surface stay out.
	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/emitted"),

		vec![
			"Mountain/registerHoverProvider",

			"VSCodeAPI/languages/registerHoverProvider",

			"hoverProvider",

			"registerHoverProvider"
		]
	);

	// Observed ports normalize to the declared union (final segment match).
	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),

		vec!["completionProvider", "registerHoverProvider"]
	);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),

		Some(true)
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/unmatched").is_empty());

	// Gap = declared - emitted - observed.
	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/gap/declared"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",

			"setNotebookTypeResolver"
		]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/gap/emitted"),

		vec![
			"Mountain/registerHoverProvider",

			"VSCodeAPI/languages/registerHoverProvider"
		]
	);

	assert!(
		crate::Support::Text::Strings::Fn(&Value, "/gap/observed").is_empty()
	);

	for Pointer in [
		"/declared",

		"/emitted",

		"/observed",

		"/gap/declared",

		"/gap/emitted",

		"/gap/observed",
	] {
		assert!(
			crate::Support::Text::Sorted::Fn(
				&crate::Support::Text::Strings::Fn(&Value, Pointer)
			),

			"{Pointer} not sorted"
		);
	}

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Coverage.json"))
			.expect("Coverage.json parses"),

		Value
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
