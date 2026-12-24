//! # Reverse::Test::Reverse::Support::Text::Summary: Summary

//! ## Contract
//!
//! - Leaf `Support::Text::Summary` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Reads the generator-emitted Water summary manifest.
pub fn Fn() -> Value {
	serde_json::from_str(include_str!("../../../../../Emit/Summary.json"))
		.expect("Emit/Summary.json parses")
}
