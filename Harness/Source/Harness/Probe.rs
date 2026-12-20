//! # Harness::Harness::Probe: resolve the probe addon path
//!
//! ## Contract
//!
//! - `Path(WaterDir) -> Result<String, String>`: resolves using
//!   `WATER_PROBE_PATH` as the explicit value and `Home::Probe()` as the
//!   fallback.
//! - `Candidates(WaterDir) -> Vec<PathBuf>`: `<WaterDir>/probe.node`,
//!   `<WaterDir>/debug/probe.node`, then `Home::Probe()`.
//! - `Resolve(WaterDir, Given) -> Result<String, String>`: pure resolution with
//!   `Home::Probe()` as the fallback.
//! - `Resolve_With(WaterDir, Given, Fallback) -> Result<String, String>`: pure
//!   resolution with an explicit fallback path.
//! - `MUST` return a non-empty trimmed `Given` verbatim without checking that
//!   it exists, except that an existing file is canonicalized to an absolute
//!   path.
//! - Every resolved existing candidate MUST be canonicalized to an absolute
//!   path so a relative `WaterDir` cannot produce a path Node resolves against
//!   its own working directory.
//! - Refuses when no candidate is a file (`Probe_Missing`, mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify that the resolved addon is a loadable native module.

use std::path::{Path, PathBuf};

use super::Home;

/// Resolves from `WATER_PROBE_PATH`, or `WaterDir` and the Land default.
///
/// # Errors
///
/// Returns `Probe_Missing` when no candidate is a file.
pub fn Path(WaterDir:&Path) -> Result<String, String> {

	let Given = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

	Resolve(WaterDir, &Given)
}

/// Candidate addon paths in priority order, including the Land default.
pub fn Candidates(WaterDir:&Path) -> Vec<PathBuf> {

	vec![
		WaterDir.join("probe.node"),

		WaterDir.join("debug").join("probe.node"),

		Home::Probe(),
	]
}

/// Pure resolution step (`Given` is the explicit path or env value).
///
/// # Errors
///
/// Returns `Probe_Missing` when no candidate is a file.
pub fn Resolve(WaterDir:&Path, Given:&str) -> Result<String, String> {

	Resolve_With(WaterDir, Given, &Home::Probe())
}

/// Pure resolution step with an explicit fallback path (for tests and callers
/// that resolve the Land default elsewhere).
///
/// # Errors
///
/// Returns `Probe_Missing` when `Given` is empty and no candidate is a file.
pub fn Resolve_With(
	WaterDir:&Path,

	Given:&str,

	Fallback:&Path,
) -> Result<String, String> {

	let Given = Given.trim();

	if !Given.is_empty() {
		let GivenPath = Path::new(Given);

		if GivenPath.is_file() {
			return Ok(Canonical(GivenPath).to_string_lossy().to_string());
		}

		return Ok(Given.to_string());
	}

	let Candidates = [
		WaterDir.join("probe.node"),

		WaterDir.join("debug").join("probe.node"),

		Fallback.to_path_buf(),
	];

	for Candidate in Candidates {
		if Candidate.is_file() {
			return Ok(Canonical(&Candidate).to_string_lossy().to_string());
		}
	}

	Err("Probe_Missing".into())
}

/// Resolves an existing path to an absolute canonical path, falling back to
/// the input unchanged when canonicalization fails.
fn Canonical(Path:&Path) -> PathBuf {

	std::fs::canonicalize(Path).unwrap_or_else(|_| Path.to_path_buf())
}
