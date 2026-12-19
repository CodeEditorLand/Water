//! # WaterHarness::Harness::Probe: resolve the probe addon path
//!
//! ## What this is
//!
//! Resolves the addon passed to `WaterShock::Multi`: an explicit path wins,
//! then `WATER_PROBE_PATH`, then `<WaterDir>/probe.node`, then
//! `<WaterDir>/debug/probe.node`, then the default Land build output
//! `<Land>/Target/debug/probe.node` (where `cargo build -p Addon` leaves it).
//!
//! ## What it refuses
//!
//! - No source naming an existing addon: `Probe_Missing`.

use std::path::{Path, PathBuf};

use super::Home;

/// Resolves from a given path, the environment, or `WaterDir`.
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
pub fn Resolve(WaterDir:&Path, Given:&str) -> Result<String, String> {
	Resolve_With(WaterDir, Given, &Home::Probe())
}

/// Pure resolution step with an explicit fallback path (for tests and callers
/// that resolve the Land default elsewhere).
pub fn Resolve_With(
	WaterDir:&Path,

	Given:&str,

	Fallback:&Path,
) -> Result<String, String> {
	let Given = Given.trim();

	if !Given.is_empty() {
		return Ok(Given.to_string());
	}

	let Candidates = [
		WaterDir.join("probe.node"),
		WaterDir.join("debug").join("probe.node"),
		Fallback.to_path_buf(),
	];

	for Candidate in Candidates {
		if Candidate.is_file() {
			return Ok(Candidate.to_string_lossy().to_string());
		}
	}

	Err("Probe_Missing".into())
}
