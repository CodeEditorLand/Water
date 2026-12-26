//! # Flow::Promotion::Target_Dir: resolved target directory
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> PathBuf`: resolves the directory holding
//!   `Coverage.json` / `RouteState.json` / `Corroboration.json` through the
//!   shared Substrate marker resolver.
//!
//! ## Limits
//!
//! - Pure path resolution; it does not check that any ledger exists.

/// Resolves the directory holding `Coverage.json` / `RouteState.json` /
/// `Corroboration.json` through the shared Substrate marker resolver.
pub(super) fn Fn(WaterDir:&Path) -> PathBuf {

	Hosted::File::ResolveMarked::Fn(
		WaterDir,

		"Target",

		&["Coverage.json", "RouteState.json", "Corroboration.json"],
	)
}

use std::path::{Path, PathBuf};
