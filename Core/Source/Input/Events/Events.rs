//! # Core::Input::Events::Events: events file resolution
//!
//! ## Contract
//!
//! - `Fn(<WaterDir>) -> Result<PathBuf, String>`: resolves
//!   `<WaterDir>/Harness/Events.json` when present, else
//!   `<WaterDir>/Events.json`.
//! - Refuses both absent with `Events_Missing: <harness> and <direct>`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Presence is checked with `is_file`; directories and broken links are not
//!   accepted.

/// Resolves the events file: `<WaterDir>/Harness/Events.json` when present,
/// else `<WaterDir>/Events.json`.
///
/// # Errors
///
/// Returns `Events_Missing: <harness> and <direct>` when neither path is a
/// file.
pub fn Fn(WaterDir:&Path) -> Result<PathBuf, String> {

	let Harness = WaterDir.join("Harness").join("Events.json");

	if Harness.is_file() {
		return Ok(Harness);
	}

	let Direct = WaterDir.join("Events.json");

	if Direct.is_file() {
		return Ok(Direct);
	}

	Err(format!(
		"Events_Missing: {} and {}",

		Harness.display(),

		Direct.display()
	))
}

use std::path::{Path, PathBuf};
