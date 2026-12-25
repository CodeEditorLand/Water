//! # Emit::Test::Support::Override::Generated: The generated output directory under a temporary `Mountain` root
//!
//! ## Contract
//!
//! - Leaf `Support::Override::Generated` of `Emit::Test`; the parent router
//!   contract applies.

/// The generated output directory under a temporary `Mountain` root.
pub(crate) fn Fn(Mountain:&Path) -> PathBuf {
	Mountain.join("Configuration").join("Generated").join("Water")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
