//! # Schema::Test::Schema::Support::Real_Features: Real_Features

//! ## Contract
//!
//! - Leaf `Support::Real_Features` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Path to the vendored VS Code `languageFeatures.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/\
		 languageFeatures.ts",
	)
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
