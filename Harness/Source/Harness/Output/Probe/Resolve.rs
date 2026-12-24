//! # Harness::Harness::Output::Probe::Resolve: Resolve
//!
//! ## Contract
//!
//! - Leaf `Resolve` of `Harness::Harness::Output::Probe`; the parent router contract applies.

use std::path::Path;

use super::Resolve_With;
use crate::Harness::Process::Home;

/// Pure resolution step (`Given` is the explicit path or env value).
///
/// # Errors
///
/// Returns `Probe_Missing` when no candidate is a file.
pub fn Fn(WaterDir:&Path, Given:&str) -> Result<String, String> {
	Resolve_With::Fn(WaterDir, Given, &Home::Probe::Fn())
}
