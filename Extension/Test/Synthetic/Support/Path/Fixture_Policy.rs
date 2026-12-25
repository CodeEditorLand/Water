//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_Policy: Fixture_Policy

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_Policy` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the fixture `Policy.json`.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Extension/Test/Fixtures/Policy.json")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
