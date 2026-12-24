//! # Flow::Test::Flow::Support::Check_Of: Check_Of

//! ## Contract
//!
//! - Leaf `Support::Check_Of` of `Flow::Test::Flow`; the parent router contract applies.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use tempfile::TempDir;

use Hosted::JSON;

use ::Flow::{Flow, Selfcheck};

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// The named check record from a selfcheck value.
pub fn Fn<'a>(Value:&'a Value, Name:&str) -> &'a Value {
	Value
		.get("checks")
		.and_then(|Item| Item.as_array())
		.expect("checks array")
		.iter()
		.find(|Item| {
			Item.get("name").and_then(|Each| Each.as_str()) == Some(Name)
		})
		.unwrap_or_else(|| panic!("missing check {Name}"))
}
