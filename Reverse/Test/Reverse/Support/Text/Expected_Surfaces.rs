//! # Reverse::Test::Reverse::Support::Text::Expected_Surfaces: Expected_Surfaces

//! ## Contract
//!
//! - Leaf `Support::Text::Expected_Surfaces` of `Reverse::Test::Reverse`; the parent router contract applies.

/// Surface stub names derived from the expected artifact paths.
pub fn Fn(Artifacts:&[String]) -> Vec<String> {
	Artifacts
		.iter()
		.filter_map(|Path| Path.strip_prefix("Reverse/Mountain/Generated/"))
		.filter_map(|Name| Name.strip_suffix(".rs"))
		.filter(|Name| *Name != "Module" && *Name != "Matrix")
		.map(|Name| Name.to_string())
		.collect()
}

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
