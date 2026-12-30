//! # Node::Test::Build::Support::Files::Patch: Patch

//! ## Contract
//!
//! - Leaf `Support::Files::Patch` of `Node::Test::Build`; the parent router
//!   contract applies.

/// The `Patch/Node.patch` file beside this crate.
pub fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("Patch/Node.patch")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
