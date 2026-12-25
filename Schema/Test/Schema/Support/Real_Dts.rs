//! # Schema::Test::Schema::Support::Real_Dts: Real_Dts

//! ## Contract
//!
//! - Leaf `Support::Real_Dts` of `Schema::Test::Schema`; the parent router
//!   contract applies.

/// Path to the vendored VS Code `vscode.d.ts`.
pub fn Fn() -> PathBuf {
	crate::Support::Repo::Fn().join(
		"Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",
	)
}

use std::path::{Path, PathBuf};

use ::Schema::Schema;
