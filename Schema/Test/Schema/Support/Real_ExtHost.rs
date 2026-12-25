//! # Schema::Test::Schema::Support::Real_ExtHost: Real_ExtHost

//! ## Contract
//!
//! - Leaf `Support::Real_ExtHost` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Path to the vendored VS Code `extHost.api.impl.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.api.impl.ts",
	)
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
