//! # Harness::Harness::Stage::Validate::Editor: editor checkout gate
//!
//! ## Contract
//!
//! - `Fn(Editor:&Path) -> Result<(), String>`: requires a directory that holds
//!   `package.json` and `src/`.
//!
//! ## Limits
//!
//! - Does not check that the editor checkout is a working git tree or that
//!   `node_modules` is installed.

/// Refuses a directory that is not a VS Code editor checkout.
///
/// # Errors
///
/// Returns `Editor_Missing` when `Editor` is not a directory,
/// `Editor_Package_Missing` when `package.json` is absent, and
/// `Editor_Source_Missing` when `src/` is absent.
pub fn Fn(Editor:&Path) -> Result<(), String> {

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

use std::path::Path;
