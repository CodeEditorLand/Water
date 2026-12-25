//! # Schema::Test::Fixture::Support::Repo: Repo

//! ## Contract
//!
//! - Leaf `Support::Repo` of `Schema::Test::Fixture`; the parent router
//!   contract applies.

/// Returns the repository root three levels above the crate manifest.
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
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
