//! # Schema::Test::Schema::Support::Repo: Repo

//! ## Contract
//!
//! - Leaf `Support::Repo` of `Schema::Test::Schema`; the parent router contract applies.

use std::path::{Path, PathBuf};

use ::Schema::Schema;

/// Returns the repository root three levels above the crate manifest.
pub fn Fn() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
