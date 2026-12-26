//! # LibraryExtension::Build::Package::Copy_Table: Copy Table
//!
//! ## Contract
//!
//! - Leaf `Copy_Table` of `LibraryExtension::Build::Package`; the parent router
//!   contract applies.

/// Copies the shared `SurfaceTable.json` and `SurfaceTable.ts` beside
/// `extension.js` when present in `WaterDir`.
///
/// # Errors
///
/// Returns the copy error of `Hosted::File::Copy`.
pub fn Fn(WaterDir:&Path, Out:&Path) -> Result<(), String> {

	for Name in ["SurfaceTable.json", "SurfaceTable.ts"] {
		let From = WaterDir.join(Name);

		if From.is_file() {
			Hosted::File::Copy::Fn(&From, &Out.join(Name))?;
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};
