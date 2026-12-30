//! # Coverage::Test::Coverage::Counts::Harness_Drained_Events_Preferred_And_Normalized: Harness_Drained_Events_Preferred_And_Normalized
//!
//! ## Contract
//!
//! - Leaf `Counts::Harness_Drained_Events_Preferred_And_Normalized` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks that `Harness/Events.json` wins over root `Events.json` and that
/// unmatched ports are kept.
#[test]
fn Fn() {

	let Root = tempfile::tempdir().expect("temp dir");

	let Dir = Root.path().join("Water");

	crate::Support::Model::Write_Schema::Fn(&Dir);

	crate::Support::Model::Write_Dictionary::Fn(&Dir);

	let Map = json!({ "files": [], "route": "Mountain" });

	let MapPath = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(MapPath.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&MapPath, &Map).expect("write map");

	crate::Support::Fixture::Write_Events::Fn(&Dir, &["completionProvider"]);

	crate::Support::Fixture::Write_Events_Harness::Fn(
		&Dir,

		&[
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/languages/registerHoverProvider",

			"Node/fs/readFileSync",
		],
	);

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),

		Some(6)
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
		crate::Support::Text::Strings::Fn(&Value, "/observed"),

		vec!["VSCodeAPI/tasks/fetchTasks", "registerHoverProvider"]
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/unmatched"),

		vec!["Node/fs/readFileSync"]
	);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),

		Some(true)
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
