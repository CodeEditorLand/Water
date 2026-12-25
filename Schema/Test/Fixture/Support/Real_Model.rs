//! # Schema::Test::Fixture::Support::Real_Model: Real_Model

//! ## Contract
//!
//! - Leaf `Support::Real_Model` of `Schema::Test::Fixture`; the parent router
//!   contract applies.

/// Parses the vendored VS Code files into the real schema model.
pub fn Fn() -> Model {
	Schema::Parse::Fn(
		&crate::Support::Real_Features::Fn(),
		&crate::Support::Real_ExtHost::Fn(),
	)
	.expect("real schema parses")
}

use std::path::{Path, PathBuf};

use ::Schema::{
	Fixture,
	Schema,
	Schema::Shape::{
		Field::Struct as Field,
		Interface::Struct as Interface,
		Method::Struct as Method,
		Method_Param::Struct as Method_Param,
		Model::Struct as Model,
	},
};
