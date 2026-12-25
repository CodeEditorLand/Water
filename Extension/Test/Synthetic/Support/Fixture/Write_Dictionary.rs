//! # LibraryExtension::Test::Synthetic::Support::Fixture::Write_Dictionary: Write_Dictionary

//! ## Contract
//!
//! - Leaf `Support::Fixture::Write_Dictionary` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Writes an empty-surface `Dictionary.json` into `Dir` and returns its path.
pub fn Fn(Dir:&Path) -> PathBuf {
	let Path = Dir.join("Dictionary.json");

	std::fs::write(&Path, "{\"surfaces\":[]}\n").expect("write dictionary");

	Path
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
