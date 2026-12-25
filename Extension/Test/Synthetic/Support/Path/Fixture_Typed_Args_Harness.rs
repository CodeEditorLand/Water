//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_Typed_Args_Harness: Fixture_Typed_Args_Harness

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_Typed_Args_Harness` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the `node` harness that exercises generated typed arguments.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Extension/Test/Fixtures/typed-args.cjs")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
