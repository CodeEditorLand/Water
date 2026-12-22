//! # Harness::Harness::Validate: argument gates before any side effect
//!
//! ## Contract
//!
//! - `Port(Port) -> Result<(), String>`: accepts every non-zero `u16`.
//! - `Editor(Editor) -> Result<(), String>`: requires a directory that holds
//!   `package.json` and `src/`.
//! - `WaterDir(WaterDir) -> Result<(), String>`: requires a non-empty path that
//!   is absent or a directory.
//! - Refuses `Port` zero (`Port_Invalid`), a non-directory editor checkout or a
//!   checkout missing `package.json` / `src/` (`Editor_Missing`,
//!   `Editor_Package_Missing`, `Editor_Source_Missing`), and an empty or
//!   non-directory output root (`WaterDir_Invalid`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not create `WaterDir` or check that it is writable.
//! - Does not check that the editor checkout is a working git tree or that
//!   `node_modules` is installed.

use std::path::Path;

/// Refuses port zero; every other `u16` is a valid inspector port.
///
/// # Errors
///
/// Returns `Port_Invalid` when `Port` is zero.
pub fn Port(Port:u16) -> Result<(), String> {

	if Port == 0 {
		return Err("Port_Invalid".into());
	}

	Ok(())
}

/// Refuses a directory that is not a VS Code editor checkout.
///
/// # Errors
///
/// Returns `Editor_Missing` when `Editor` is not a directory,
/// `Editor_Package_Missing` when `package.json` is absent, and
/// `Editor_Source_Missing` when `src/` is absent.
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
///
/// # Errors
///
/// Returns `WaterDir_Invalid` when the path is empty or exists as a
/// non-directory.
pub fn WaterDir(WaterDir:&Path) -> Result<(), String> {

	if WaterDir.as_os_str().is_empty() {
		return Err("WaterDir_Invalid".into());
	}

	if WaterDir.exists() && !WaterDir.is_dir() {
		return Err("WaterDir_Invalid".into());
	}

	Ok(())
}
