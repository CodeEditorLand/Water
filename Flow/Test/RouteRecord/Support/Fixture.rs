//! # Flow::Test::RouteRecord::Support::Fixture: Fixture

//! ## Contract
//!
//! - Leaf `Support::Fixture` of `Flow::Test::RouteRecord`; the parent router
//!   contract applies.

/// Builds a temporary water directory with a `Coverage.json` marker.
pub fn Fn() -> (TempDir, PathBuf) {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Dir = Temp.path().to_path_buf();

	std::fs::write(Dir.join("Coverage.json"), "{}").expect("write marker");

	(Temp, Dir)
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tempfile::TempDir;
