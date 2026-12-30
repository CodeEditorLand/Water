//! # Flow::RouteRecord::Target_Dir: resolved target directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> PathBuf`: resolves the directory holding the Water
//!   ledgers through the shared Substrate marker resolver (`WaterDir` when it
//!   holds `Coverage.json` / `RouteState.json` / `Routes.json` / `Policy.json`,
//!   otherwise `WaterDir/Target`).
//!
//! ## Limits
//!
//! - Pure path resolution; it does not check that any ledger exists.

/// Resolves the directory holding the Water ledgers through the shared
/// Substrate marker resolver.
pub(super) fn Fn(WaterDir:&Path) -> PathBuf {

	Hosted::File::ResolveMarked::Fn(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json", "Routes.json", "Policy.json"],
	)
}

use std::path::{Path, PathBuf};
