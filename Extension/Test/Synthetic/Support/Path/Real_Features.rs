//! # LibraryExtension::Test::Synthetic::Support::Path::Real_Features: Real_Features

//! ## Contract
//!
//! - Leaf `Support::Path::Real_Features` of
//!   `LibraryExtension::Test::Synthetic`; the parent router contract applies.

/// Path to the real VS Code `languageFeatures.ts` source in the dependency
/// tree.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
