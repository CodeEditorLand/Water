//! # Schema::Test::Fixture::Support::Real_Features: Real_Features

//! ## Contract
//!
//! - Leaf `Support::Real_Features` of `Schema::Test::Fixture`; the parent
//!   router contract applies.

/// Path to the vendored VS Code `languageFeatures.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(concat!(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/",
		"common/services/languageFeatures.ts"
	))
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
