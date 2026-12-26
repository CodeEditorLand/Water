//! # Coverage::Test::Coverage::Counts::Observed_From_Tile_Receipts_When_No_Events: Observed_From_Tile_Receipts_When_No_Events
//!
//! ## Contract
//!
//! - Leaf `Counts::Observed_From_Tile_Receipts_When_No_Events` of
//!   `Coverage::Test::Coverage`; the parent router contract applies.

/// Checks observation from `Tile/**/*.json` when no events file exists.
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

	let TilePath = Dir.join("Tile").join("R3").join("hover.json");

	std::fs::create_dir_all(TilePath.parent().expect("tile parent"))
		.expect("create Tile dir");

	JSON::Write::Fn(
		&TilePath,

		&json!({
			"Id": "R3/hoverProvider",
			"Route": "R3",
			"State": "Observed",
			"Surface": "hoverProvider"
		}),
	)
	.expect("write tile receipt");

	let Value =
		Coverage::Fn(&Dir, &Root.path().join("Missing")).expect("coverage");

	assert_eq!(
		Value.pointer("/counts/declared").and_then(|Item| Item.as_u64()),

		Some(6)
	);

	assert_eq!(
		Value.pointer("/counts/emitted").and_then(|Item| Item.as_u64()),

		Some(0)
	);

	assert_eq!(
		Value.pointer("/counts/observed").and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert_eq!(
		Value.pointer("/counts/gap").and_then(|Item| Item.as_u64()),

		Some(5)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/observed"),

		vec!["hoverProvider"]
	);

	assert_eq!(
		Value.get("observedPresent").and_then(|Item| Item.as_bool()),

		Some(true)
	);

	assert_eq!(
		crate::Support::Text::Strings::Fn(&Value, "/gap/declared"),

		vec![
			"VSCodeAPI/tasks/fetchTasks",

			"VSCodeAPI/tasks/registerTaskProvider",

			"completionProvider",

			"registerHoverProvider",

			"setNotebookTypeResolver"
		]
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
