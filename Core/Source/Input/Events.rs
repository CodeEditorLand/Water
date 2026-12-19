//! # Core::Input::Events: events file resolution
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<PathBuf, String>`: resolves
//!   `<WaterDir>/Harness/events.json` when present, else
//!   `<WaterDir>/events.json`.
//! - Refuses both absent with `Events_Missing: <harness> and <direct>`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Presence is checked with `is_file`; directories and broken links are not
//!   accepted.

use std::path::{Path, PathBuf};

/// Resolves the events file: `<WaterDir>/Harness/events.json` when present,
/// else `<WaterDir>/events.json`.
///
/// # Errors
///
/// Returns `Events_Missing: <harness> and <direct>` when neither path is a
/// file.
pub fn Fn(WaterDir:&Path) -> Result<PathBuf, String> {
	let Harness = WaterDir.join("Harness").join("events.json");

	if Harness.is_file() {
		return Ok(Harness);
	}

	let Direct = WaterDir.join("events.json");

	if Direct.is_file() {
		return Ok(Direct);
	}

	Err(format!(
		"Events_Missing: {} and {}",
		Harness.display(),
		Direct.display()
	))
}
