//! # Coverage::Test::Coverage::Counts::Parses_Editor_When_Schema_JSON_Is_Absent: Parses_Editor_When_Schema_JSON_Is_Absent
//!
//! ## Contract
//!
//! - Leaf `Counts::Parses_Editor_When_Schema_JSON_Is_Absent` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that a missing `Schema.json` falls back to parsing the Editor via
/// `Schema`.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	std::fs::create_dir_all(&Dir).expect("create water dir");

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	crate::Support::Model::Write_Map::Fn(&Dir);

	let Editor = Root.path().join("Editor");

	let Staging = Root.path().join("Staging");

	Schema::Fixture::Fn(&crate::Support::Model::Model::Fn(), &Staging)
		.expect("generate TS fixtures");

	let FeaturesDir = Editor
		.join("src")
		.join("vs")
		.join("editor")
		.join("common")
		.join("services");

	let ExtHostDir = Editor
		.join("src")
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common");

	std::fs::create_dir_all(&FeaturesDir).expect("create features dir");

	std::fs::create_dir_all(&ExtHostDir).expect("create extHost dir");

	std::fs::copy(
		Staging.join("languageFeatures.ts"),

		FeaturesDir.join("languageFeatures.ts"),
	)
	.expect("copy languageFeatures.ts");

	std::fs::copy(
		Staging.join("extHost.api.impl.ts"),

		ExtHostDir.join("extHost.api.impl.ts"),
	)
	.expect("copy extHost.api.impl.ts");

	let Value = Coverage::Fn(&Dir, &Editor).expect("coverage from Editor");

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

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),

		Some(false)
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
