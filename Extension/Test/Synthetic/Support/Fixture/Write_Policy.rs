//! # LibraryExtension::Test::Synthetic::Support::Fixture::Write_Policy: Write_Policy

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Policy` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Copies the fixture policy to `Dir/Policy.json` and returns its path.
pub fn Fn(Dir:&Path) -> PathBuf {
	let Path = Dir.join("Policy.json");

	std::fs::copy(crate::Support::Path::Fixture_Policy::Fn(), &Path)
		.expect("copy policy fixture");

	Path
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
