//! # LibraryExtension::Test::Synthetic::Support::Path::Real_ExtHost: Real_ExtHost

//! ## Contract
//!
//! - Leaf `Support::Path::Real_ExtHost` of `LibraryExtension::Test::Synthetic`;
//!   the parent router contract applies.

/// Path to the real VS Code `extHost.api.impl.ts` source.
pub fn Fn() -> PathBuf {
	crate::Support::Path::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use ::LibraryExtension::{Build, Extension as Compiled, Synthetic};
use ::Schema::Schema::Shape::Model::Struct as Model;
