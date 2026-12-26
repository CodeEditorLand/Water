//! # Harness::Harness::Stage::Validate: argument gates before any side effect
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

pub mod Editor;

pub mod WaterDir;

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

use std::path::Path;
