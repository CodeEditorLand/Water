//! # Reverse::Test::Reverse::Support::Text::Count: Count

//! ## Contract
//!
//! - Leaf `Support::Text::Count` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Reads a numeric count from `/counts/<Name>`.
pub fn Fn(Value:&Value, Name:&str) -> Option<u64> {
	Value.pointer(&format!("/counts/{Name}")).and_then(|Item| Item.as_u64())
}
