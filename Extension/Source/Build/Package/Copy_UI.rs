//! # LibraryExtension::Build::Package::Copy_UI: Copy UI
//!
//! ## Contract
//!
//! - Leaf `Copy_UI` of `LibraryExtension::Build::Package`; the parent router
//!   contract applies.

/// Copies the generated `WaterDir/UI.json` scenario table to
/// `Out/UIScenarios.json` when present.
///
/// # Errors
///
/// Returns the copy error of `Hosted::File::Copy`.
pub fn Fn(WaterDir:&Path, Out:&Path) -> Result<(), String> {

	let From = WaterDir.join("UI.json");

	if From.is_file() {
		Hosted::File::Copy::Fn(&From, &Out.join("UIScenarios.json"))?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};
