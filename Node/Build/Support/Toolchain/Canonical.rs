//! # Node::Build::Support::Toolchain::Canonical: canonicalise or keep a path

pub(in crate::Build) fn Fn(Path:&Path) -> PathBuf {

	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}

use std::path::{Path, PathBuf};
