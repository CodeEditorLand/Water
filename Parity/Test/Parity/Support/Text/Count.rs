//! # Parity::Test::Parity::Support::Text::Count: Count

//! ## Contract
//!
//! - Leaf `Support::Text::Count` of `Parity::Test::Parity`; the parent router contract applies.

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

/// Reads a numeric `/counts/<Name>` value.
pub fn Fn(Value:&Value, Name:&str) -> Option<u64> {
	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}
