//! # LibraryExtension::Test::Synthetic::Support::Path::Fixture_VSCode_Dts: Fixture_VSCode_Dts

//! ## Contract
//!
//! - Leaf `Support::Path::Fixture_VSCode_Dts` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the fixture `vscode.d.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn()
		.join("Element/Water/Schema/Test/Fixtures/vscode.d.ts")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
