//! # Harness::Harness::Output::Probe::Canonical: Canonical
//!
//! ## Contract
//!
//! - Leaf `Canonical` of `Harness::Harness::Output::Probe`; the parent router
//!   contract applies.

/// Resolves an existing path to an absolute canonical path, falling back to
/// the input unchanged when canonicalization fails.
pub(super) fn Fn(Path:&Path) -> PathBuf {

	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}

use std::path::{Path, PathBuf};
