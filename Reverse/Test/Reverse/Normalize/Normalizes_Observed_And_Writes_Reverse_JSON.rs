//! # Reverse::Test::Reverse::Normalize::Normalizes_Observed_And_Writes_Reverse_JSON: Normalizes_Observed_And_Writes_Reverse_JSON
//!
//! ## Contract
//!
//! - Leaf `Normalize::Normalizes_Observed_And_Writes_Reverse_JSON` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Asserts counts, surface lists, the exact top-level keys, the written file
/// and the sorted artifact list for one reverse run.
#[test]
fn Fn() {
	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Fixture::Write_Schema::Fn(&Dir);

	crate::Support::Fixture::Write_Dictionary::Fn(&Dir);

	crate::Support::Fixture::Write_Map::Fn(&Dir);

	crate::Support::Fixture::Write_Events_Root::Fn(
		&Dir,
		&["VSCodeAPI/languages/registerHoverProvider", "completionProvider"],
	);

	let Value = Reverse::Fn::Fn(&Dir).expect("reverse");

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "aliases"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared"), Some(7));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "schema_observed"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_observed"), Some(0));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "emitted"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "declared_only"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "dictionary_only"), Some(2));

	assert_eq!(crate::Support::Text::Count::Fn(&Value, "unmatched"), Some(0));

	let Summary = crate::Support::Text::Summary::Fn();

	let Expected_Artifacts = crate::Support::Text::Expected_Artifacts::Fn(&Summary);

	let Expected_Surfaces = crate::Support::Text::Expected_Surfaces::Fn(&Expected_Artifacts);

	assert_eq!(
		crate::Support::Text::Count::Fn(&Value, "artifacts"),
		Some(Expected_Artifacts.len() as u64)
	);

	assert_eq!(
		crate::Support::Text::Count::Fn(&Value, "artifacts"),
		Summary["reverse"]["counts"]["artifacts"].as_u64()
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/aliases").is_empty());

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),
		vec!["completionProvider", "registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/declared_only"),
		vec!["hoverProvider", "setNotebookTypeResolver"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/dictionary_only"),
		vec![
			"VSCodeAPI/tasks/fetchTasks",
			"VSCodeAPI/tasks/registerTaskProvider"
		]
	);

	assert!(crate::Support::Text::Strings::Fn(&Value, "/unmatched").is_empty());

	// Exact rows only; fuzzy/none rows are gap rows and are not emitted.
	assert!(
		!crate::Support::Text::Strings::Fn(&Value, "/observed")
			.iter()
			.any(|Name| Name.contains("CompletionItem"))
	);

	// Top-level shape is exactly the seven documented keys.
	let Object = Value.as_object().expect("object");

	let Keys:BBTreeSet<&str> = Object.keys().map(|Key| Key.as_str()).collect();

	assert_eq!(
		Keys,
		BBTreeSet::from([
			"counts",
			"aliases",
			"observed",
			"unmatched",
			"declared_only",
			"dictionary_only",
			"artifacts"
		])
	);

	assert_eq!(
		JSON::Read::Fn(&Dir.join("Reverse.json")).expect("Reverse.json parses"),
		Value
	);

	// Every declared surface plus Module.rs and Matrix.rs is on disk.
	for Surface in &Expected_Surfaces {
		assert!(
			Dir.join("Reverse/Mountain/Generated")
				.join(format!("{Surface}.rs"))
				.is_file(),
			"missing stub for {Surface}"
		);
	}

	assert!(Dir.join("Reverse/Mountain/Generated/Module.rs").is_file());

	assert!(Dir.join("Reverse/Mountain/Generated/Matrix.rs").is_file());

	let Artifacts = crate::Support::Text::Strings::Fn(&Value, "/artifacts");

	assert_eq!(Artifacts, Expected_Artifacts);

	let mut Sorted = Artifacts.clone();

	Sorted.sort();

	assert_eq!(Artifacts, Sorted);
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
