//! # Node::Test::Build::Support::Files::Native_Patch: Native_Patch

//! ## Contract
//!
//! - Leaf `Support::Files::Native_Patch` of `Node::Test::Build`; the parent
//!   router contract applies.

/// The `Patch/Native.patch` file beside this crate.
pub fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("Patch/Native.patch")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
