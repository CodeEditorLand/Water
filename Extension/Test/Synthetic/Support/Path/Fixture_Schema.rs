//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_Schema: Fixture_Schema

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_Schema` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the fixture `Schema.json`.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Extension/Test/Fixtures/Schema.json")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
