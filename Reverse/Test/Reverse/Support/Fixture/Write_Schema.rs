//! # Reverse::Test::Reverse::Support::Fixture::Write_Schema: Write_Schema

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Schema` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Writes a typed `Schema.json` into `Dir`.
pub fn Fn(Dir:&Path) {
	std::fs::create_dir_all(Dir).expect("create water dir");

	JSON::Write::Fn(&Dir.join("Schema.json"), &crate::Support::Fixture::Model::Fn())
		.expect("write Schema.json");
}
