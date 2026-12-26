//! # Node::Test::Build::Support::Repo::Filler: Filler

//! ## Contract
//!
//! - Leaf `Support::Repo::Filler` of `Node::Test::Build`; the parent router
//!   contract applies.

/// `Count` filler comment lines, used to position the logged hunks.
pub fn Fn(Count:usize) -> String {

	(0..Count).map(|Index| format!("// filler {}\n", Index)).collect()
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
