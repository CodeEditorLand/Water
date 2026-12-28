//! # Flow::Test::RouteRecord::Support::Expected: Expected

//! ## Contract
//!
//! - Leaf `Support::Expected` of `Flow::Test::RouteRecord`; the parent router
//!   contract applies.

/// Reads one pinned route summary count.
pub fn Fn(Summary:&Value, Key:&str) -> u64 {

	Summary["route"]["counts"][Key].as_u64().unwrap_or_else(|| {
		panic!("missing route summary count {Key}: {Summary}")
	})
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
