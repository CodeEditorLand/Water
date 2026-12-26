//! # Node::Test::Build::Support::Files::Node: Node

//! ## Contract
//!
//! - Leaf `Support::Files::Node` of `Node::Test::Build`; the parent router
//!   contract applies.

/// The local Node checkout the fixture sources are read from.
pub fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../../Dependency/Development/Dependency/node")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
