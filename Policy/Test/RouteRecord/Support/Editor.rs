//! # Policy::Test::RouteRecord::Support::Editor: Editor

//! ## Contract
//!
//! - Leaf `Support::Editor` of `Policy::Test::RouteRecord`; the parent router
//!   contract applies.

/// Pinned VS Code Editor path used by the Policy suite.
pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

use std::path::PathBuf;

use serde_json::Value;
