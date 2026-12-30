//! # Flow::Test::RouteRecord::Support::Count: Count

//! ## Contract
//!
//! - Leaf `Support::Count` of `Flow::Test::RouteRecord`; the parent router
//!   contract applies.

/// Reads one JSON field as `u64`.
pub fn Fn(Value:&Value, Key:&str) -> u64 {

	Value["counts"][Key]
		.as_u64()
		.unwrap_or_else(|| panic!("missing count {Key}: {}", Value["counts"]))
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
