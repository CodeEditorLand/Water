//! # Reverse::Test::Reverse::Support::Fixture::Row: Row

//! ## Contract
//!
//! - Leaf `Support::Fixture::Row` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// One drained event row.
pub fn Fn(Port:&str) -> Value {
	json!({
		"ArgsBytes": 0,
		"DurationMS": 0,
		"Error": false,
		"Flow": "flow",
		"PID": 1,
		"Port": Port,
		"ResultBytes": 0,
		"Stack": [Port]
	})
}
