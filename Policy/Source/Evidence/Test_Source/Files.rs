//! # Policy::Evidence::Test_Source::Files: sorted VS Code API test files
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Vec<PathBuf>`: sorted `.ts` files under `Root`; empty
//!   when `Root` is missing.
//!
//! ## Limits
//!
//! - Discovery is bounded to `src/vs/workbench/api/test`; other test trees are
//!   not scanned.
//! - Skips unreadable entries silently (mechanism: `Hosted::Walk`).

/// Sorted `.ts` files under the VS Code API test root.
pub fn Fn(Editor:&Path) -> Vec<PathBuf> {

	let Root = super::Root(Editor);

	if !Root.is_dir() {
		return Vec::new();
	}

	Hosted::Walk::FilesAnySkipping::Fn(&Root, &["ts"], &[])
}

use std::path::{Path, PathBuf};
