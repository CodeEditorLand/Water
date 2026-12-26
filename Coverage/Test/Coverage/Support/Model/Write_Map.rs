//! # Coverage::Test::Coverage::Support::Model::Write_Map: Write_Map

//! ## Contract
//!
//! - Leaf `Support::Model::Write_Map` of `Coverage::Test::Coverage`; the parent
//!   router contract applies.

/// Writes a `Map/Mountain.json` with exact, fuzzy and none rows.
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
