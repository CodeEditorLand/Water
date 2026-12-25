//! # LibraryExtension::Test::Synthetic::Support::Model::Real_Or_Fixture_Model: Real_Or_Fixture_Model

//! ## Contract
//!
//! - Leaf `Support::Model::Real_Or_Fixture_Model` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Parses the real VS Code sources when both exist, otherwise the fixtures.
pub fn Fn() -> Model {
	let Features = crate::Support::Path::Real_Features::Fn();

	let ExtHost = crate::Support::Path::Real_ExtHost::Fn();

	if Features.is_file() && ExtHost.is_file() {
		return ::Schema::Schema::Parse::Fn(&Features, &ExtHost)
			.expect("real VS Code schema parses");
	}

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
