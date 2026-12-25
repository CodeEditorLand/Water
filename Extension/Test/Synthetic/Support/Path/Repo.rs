//! # LibraryExtension::Test::Synthetic::Support::Path::Repo: Repo

//! ## Contract
//!
//! - Leaf `Support::Path::Repo` of `LibraryExtension::Test::Synthetic`; the
//!   parent router contract applies.

/// Repository root above the crate (`../../..` from the manifest directory).
pub fn Fn() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
