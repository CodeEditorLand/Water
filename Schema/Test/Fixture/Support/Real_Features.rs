//! # Schema::Test::Fixture::Support::Real_Features: Real_Features

//! ## Contract
//!
//! - Leaf `Support::Real_Features` of `Schema::Test::Fixture`; the parent router contract applies.

/// Path to the vendored VS Code `languageFeatures.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/",
		"common/services/languageFeatures.ts"
	))
}

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
