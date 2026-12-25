//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_VSCode_Stub: Fixture_VSCode_Stub

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_VSCode_Stub` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the `vscode` stub module the typed-args harness imports.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Extension/Test/Fixtures/vscode-stub.js")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
