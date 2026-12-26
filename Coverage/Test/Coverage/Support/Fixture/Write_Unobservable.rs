//! # Coverage::Test::Coverage::Support::Fixture::Write_Unobservable: Write_Unobservable

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Unobservable` of `Coverage::Test::Coverage`;
//!   the parent router contract applies.

/// Writes `<Dir>/Unobservable.json` rows `{Surface, Witness}`.
pub fn Fn(Dir:&Path, Rows:&[(&str, &str)]) {

	let Items:Vec<serde_json::Value> = Rows
		.iter()
		.map(|(Surface, Witness)| {
			json!({
				"Surface": Surface,
				"Witness": Witness
			})
		})
		.collect();

	JSON::Write::Fn(&Dir.join("Unobservable.json"), &json!(Items))
		.expect("write Unobservable.json");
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
