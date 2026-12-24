//! # Reverse::Test::Reverse::Support::Fixture::Write_Map: Write_Map

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Map` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Writes `Map/Mountain.json` with exact, fuzzy and none rows.
pub fn Fn(Dir:&Path) {
	let Map = json!({
		"files": [
			{
				"candidate": "registerHoverProvider",
				"match": "exact",
				"score": 1,
				"surface": "registerHoverProvider",
				"tile": "Mountain/registerHoverProvider"
			},
			{
				"candidate": "VSCodeAPI/languages/registerDefinitionProvider",
				"match": "exact",
				"score": 1,
				"surface": "VSCodeAPI/languages/registerDefinitionProvider",
				"tile": "Mountain/VSCodeAPI/languages/registerDefinitionProvider"
			},
			{
				"candidate": "VSCodeAPI/languages/registerCompletionItemProvider",
				"match": "fuzzy",
				"score": 2,
				"surface": "VSCodeAPI/languages/registerCompletionItemProvider",
				"tile": "Mountain/VSCodeAPI/languages/registerCompletionItemProvider"
			},
			{
				"candidate": "",
				"match": "none",
				"score": 0,
				"surface": "",
				"tile": ""
			}
		],
		"route": "Mountain"
	});

	let Path = Dir.join("Map").join("Mountain.json");

	std::fs::create_dir_all(Path.parent().expect("Map parent"))
		.expect("create Map dir");

	JSON::Write::Fn(&Path, &Map).expect("write Mountain map");
}
