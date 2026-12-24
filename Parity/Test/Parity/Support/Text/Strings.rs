//! # Parity::Test::Parity::Support::Text::Strings: Strings

//! ## Contract
//!
//! - Leaf `Support::Text::Strings` of `Parity::Test::Parity`; the parent router contract applies.

/// Reads a JSON array pointer as strings.
pub fn Fn(Value:&Value, Pointer:&str) -> Vec<String> {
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

use serde_json::{Value, json};

use tempfile::TempDir;

use ::Parity::Parity;

use Hosted::JSON;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
