//! # Harness::Harness::Output::Probe::Path: Path
//!
//! ## Contract
//!
//! - Leaf `Path` of `Harness::Harness::Output::Probe`; the parent router
//!   contract applies.

/// Resolves from `WATER_PROBE_PATH`, or `WaterDir` and the Land default.
///
/// # Errors
///
/// Returns `Probe_Missing` when no candidate is a file.
pub fn Fn(WaterDir:&Path) -> Result<String, String> {

	let Given = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

	Resolve::Fn(WaterDir, &Given)
}

use std::path::Path;

use super::Resolve;
