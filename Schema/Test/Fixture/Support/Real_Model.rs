//! # Schema::Test::Fixture::Support::Real_Model: Real_Model

//! ## Contract
//!
//! - Leaf `Support::Real_Model` of `Schema::Test::Fixture`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;

/// Parses the vendored VS Code files into the real schema model.
pub fn Fn() -> Model {
	Schema::Parse::Fn(&crate::Support::Real_Features::Fn(), &crate::Support::Real_ExtHost::Fn())
		.expect("real schema parses")
}
