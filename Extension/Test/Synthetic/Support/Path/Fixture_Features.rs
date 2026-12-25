//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_Features: Fixture_Features

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_Features` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the fixture `languageFeatures.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Schema/Test/Fixtures/languageFeatures.ts")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
