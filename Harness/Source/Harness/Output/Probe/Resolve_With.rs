//! # Harness::Harness::Output::Probe::Resolve_With: Resolve With
//!
//! ## Contract
//!
//! - Leaf `Resolve_With` of `Harness::Harness::Output::Probe`; the parent
//!   router contract applies.

/// Pure resolution step with an explicit fallback path (for tests and callers
/// that resolve the Land default elsewhere).
///
/// # Errors
///
/// Returns `Probe_Missing` when `Given` is empty and no candidate is a file.
pub fn Fn(
	WaterDir:&Path,

	Given:&str,

	Fallback:&Path,
) -> Result<String, String> {

	let Given = Given.trim();

	if !Given.is_empty() {
		let GivenPath = Path::new(Given);

		if GivenPath.is_file() {
			return Ok(Canonical::Fn(GivenPath).to_string_lossy().to_string());
		}

		return Ok(Given.to_string());
	}

	for Candidate in [
		WaterDir.join("probe.node"),

		WaterDir.join("debug").join("probe.node"),

		Fallback.to_path_buf(),
	] {
		if Candidate.is_file() {
			return Ok(Canonical::Fn(&Candidate).to_string_lossy().to_string());
		}
	}

	Err("Probe_Missing".into())
}

use std::path::{Path, PathBuf};

use super::Canonical;
