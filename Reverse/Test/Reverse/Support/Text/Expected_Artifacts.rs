//! # Reverse::Test::Reverse::Support::Text::Expected_Artifacts: Expected_Artifacts

//! ## Contract
//!
//! - Leaf `Support::Text::Expected_Artifacts` of `Reverse::Test::Reverse`; the parent router contract applies.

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

/// Sorted reverse-pass artifact paths from the emitted summary.
pub fn Fn(Summary:&Value) -> Vec<String> {
	crate::Support::Text::Strings::Fn(Summary, "/reverse/artifacts")
}
