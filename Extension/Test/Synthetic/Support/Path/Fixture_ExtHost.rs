//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_ExtHost: Fixture_ExtHost

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_ExtHost` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the fixture `extHost.api.impl.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Schema/Test/Fixtures/extHost.api.impl.ts")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
