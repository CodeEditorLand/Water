//! # Schema::Test::Fixture::Support::Repo: Repo

//! ## Contract
//!
//! - Leaf `Support::Repo` of `Schema::Test::Fixture`; the parent router contract applies.

/// Returns the repository root three levels above the crate manifest.
pub fn Fn() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }

use std::path::{Path, PathBuf};

use ::Schema::Fixture;

use ::Schema::Schema;

use ::Schema::Schema::Shape::Field::Struct as Field;

use ::Schema::Schema::Shape::Interface::Struct as Interface;

use ::Schema::Schema::Shape::Method::Struct as Method;

use ::Schema::Schema::Shape::Method_Param::Struct as Method_Param;

use ::Schema::Schema::Shape::Model::Struct as Model;
