//! # Schema::Test::Schema::Support::Real_Protocol: Real_Protocol

//! ## Contract
//!
//! - Leaf `Support::Real_Protocol` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Path to the vendored VS Code `extHost.protocol.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/\
		 extHost.protocol.ts",
	)
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
