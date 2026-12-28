//! # Coverage::Test::Coverage::Support::Fixture::Write_Generated: Write_Generated

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Generated` of `Coverage::Test::Coverage`;
//!   the parent router contract applies.

/// Writes the generated Water artifact whose keys are schema fields.
pub fn Fn(Dir:&Path) {

	let Path = Dir
		.join("Generated")
		.join("Water")
		.join("ILanguageFeaturesService.json");

	std::fs::create_dir_all(Path.parent().expect("generated parent"))
		.expect("create generated dir");

	JSON::Write::Fn(
		&Path,

		&json!({
			"hoverProvider": "VSCodeAPI/languages/registerHoverProvider"
		}),
	)
	.expect("write generated artifact");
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
