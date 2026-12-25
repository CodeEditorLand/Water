//! # LibraryExtension::Test::Synthetic::Support::Model::Fixture_Model: Fixture_Model

//! ## Contract
//!
//! - Leaf `Support::Model::Fixture_Model` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Parses the fixture sources into a schema model.
pub fn Fn() -> Model {
	::Schema::Schema::Parse::Fn(
		&crate::Support::Path::Fixture_Features::Fn(),
		&crate::Support::Path::Fixture_ExtHost::Fn(),
	)
	.expect("fixture schema parses")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
