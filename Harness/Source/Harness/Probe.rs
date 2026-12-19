//! # WaterHarness::Harness::Probe: resolve the probe addon path
//!
//! ## What this is
//!
//! Resolves the addon passed to `WaterShock::Multi`: an explicit path wins,
//! then `WATER_PROBE_PATH`, then `<WaterDir>/probe.node`, then
//! `<WaterDir>/debug/probe.node` (where `cargo build -p Addon` leaves the
//! symlink when `WaterDir` is `Element/Water/Target`).
//!
//! ## What it refuses
//!
//! - No source naming an existing addon: `Probe_Missing`.

use std::path::Path;

/// Resolves from a given path, the environment, or `WaterDir`.
pub fn Path(WaterDir:&Path) -> Result<String, String> {
	let Given = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

	Resolve(WaterDir, &Given)
}

/// Pure resolution step (`Given` is the explicit path or env value).
pub fn Resolve(WaterDir:&Path, Given:&str) -> Result<String, String> {
	let Given = Given.trim();

	if !Given.is_empty() {
		return Ok(Given.to_string());
	}

	for Candidate in
		[WaterDir.join("probe.node"), WaterDir.join("debug").join("probe.node")]
	{
		if Candidate.is_file() {
			return Ok(Candidate.to_string_lossy().to_string());
		}
	}

	Err("Probe_Missing".into())
}
