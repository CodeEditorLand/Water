//! # Schema::Test::Fixture::Support::Real_ExtHost: Real_ExtHost

//! ## Contract
//!
//! - Leaf `Support::Real_ExtHost` of `Schema::Test::Fixture`; the parent router contract applies.

/// Path to the vendored VS Code `extHost.api.impl.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/",
		"api/common/extHost.api.impl.ts"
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
