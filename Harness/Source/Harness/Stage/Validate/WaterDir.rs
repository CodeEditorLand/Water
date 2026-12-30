//! # Harness::Harness::Stage::Validate::WaterDir: output root gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<(), String>`: requires a non-empty path that
//!   is absent or a directory.
//!
//! ## Limits
//!
//! - Does not create `WaterDir` or check that it is writable.

/// Refuses an empty path or an existing non-directory output root.
///
/// # Errors
///
/// Returns `WaterDir_Invalid` when the path is empty or exists as a
/// non-directory.
pub fn Fn(WaterDir:&Path) -> Result<(), String> {

	if WaterDir.as_os_str().is_empty() {
		return Err("WaterDir_Invalid".into());
	}

	if WaterDir.exists() && !WaterDir.is_dir() {
		return Err("WaterDir_Invalid".into());
	}

	Ok(())
}

use std::path::Path;
