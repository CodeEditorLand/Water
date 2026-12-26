//! # Flow::Test::RouteRecord::Support::Summary: Summary

//! ## Contract
//!
//! - Leaf `Support::Summary` of `Flow::Test::RouteRecord`; the parent router
//!   contract applies.

/// Reads the generator-emitted Water summary manifest.
pub fn Fn() -> Value {

	serde_json::from_str(include_str!("../../../../Emit/Summary.json"))
		.expect("Emit/Summary.json parses")
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
