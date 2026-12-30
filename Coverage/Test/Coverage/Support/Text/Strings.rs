//! # Coverage::Test::Coverage::Support::Text::Strings: Strings

//! ## Contract
//!
//! - Leaf `Support::Text::Strings` of `Coverage::Test::Coverage`; the parent
//!   router contract applies.

/// Reads a JSON pointer array into a vector of strings.
pub fn Fn(Value:&serde_json::Value, Pointer:&str) -> Vec<String> {

	Value
		.pointer(Pointer)
		.and_then(|Item| Item.as_array())
		.expect("array pointer")
		.iter()
		.map(|Item| Item.as_str().expect("string item").to_string())
		.collect()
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
