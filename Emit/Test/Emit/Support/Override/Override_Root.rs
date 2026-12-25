//! # Emit::Test::Support::Override::Override_Root: The authored override root under a temporary `Water` directory
//!
//! ## Contract
//!
//! - Leaf `Support::Override::Override_Root` of `Emit::Test`; the parent router
//!   contract applies.

/// The authored override root under a temporary `Water` directory.
pub(crate) fn Fn(WaterDir:&Path) -> PathBuf {
	WaterDir.join("Override").join("Water")
}

use std::path::{Path, PathBuf};

use tempfile::TempDir;
use ::Emit::{Emit, Write};
