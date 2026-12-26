//! # Harness::Harness::Process::Environment::Directory: production environment dir
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> PathBuf`:
//!   `<WaterDir>/Harness/Environment/production`.
//!
//! ## Limits
//!
//! - Pure path derivation; it does not create or check the directory.

/// `<WaterDir>/Harness/Environment/production`.
pub fn Fn(WaterDir:&Path) -> PathBuf {

	WaterDir.join("Harness").join("Environment").join("production")
}

use std::path::{Path, PathBuf};
