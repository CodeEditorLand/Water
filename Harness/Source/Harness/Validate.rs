//! # WaterHarness::Harness::Validate: argument gates before any side effect
//!
//! ## What this is
//!
//! The three checks `Fn` runs first: a non-zero inspector port, an editor
//! checkout with `package.json` and `src/`, and a usable `WaterDir`.
//!
//! ## What it refuses
//!
//! - `Port_Invalid` when `Port` is zero.
//! - `Editor_Missing` / `Editor_Package_Missing` / `Editor_Source_Missing` when
//!   the editor checkout is not a VS Code source tree.
//! - `WaterDir_Invalid` when the output root is empty or is a file.

use std::path::Path;

/// Refuses port zero; every other `u16` is a valid inspector port.
pub fn Port(Port:u16) -> Result<(), String> {
	if Port == 0 {
		return Err("Port_Invalid".into());
	}

	Ok(())
}

/// Refuses a directory that is not a VS Code editor checkout.
pub fn Editor(Editor:&Path) -> Result<(), String> {
	if !Editor.is_dir() {
		return Err("Editor_Missing".into());
	}

	if !Editor.join("package.json").is_file() {
		return Err("Editor_Package_Missing".into());
	}

	if !Editor.join("src").is_dir() {
		return Err("Editor_Source_Missing".into());
	}

	Ok(())
}

/// Refuses an empty path or an existing non-directory output root.
pub fn WaterDir(WaterDir:&Path) -> Result<(), String> {
	if WaterDir.as_os_str().is_empty() {
		return Err("WaterDir_Invalid".into());
	}

	if WaterDir.exists() && !WaterDir.is_dir() {
		return Err("WaterDir_Invalid".into());
	}

	Ok(())
}
