//! # Policy::Test::Policy::Support::Editor: Editor

//! ## Contract
//!
//! - Leaf `Support::Editor` of `Policy::Test::Policy`; the parent router
//!   contract applies.

pub fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

use std::path::{Path, PathBuf};

use serde_json::Value;
