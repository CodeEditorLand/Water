//! # Shock::Probe::Attach::ResolveProbe: resolve the probe addon path
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path, Given:&str) -> Result<String, String>`: resolves the
//!   addon path from the argument, then `WATER_PROBE_PATH`, then
//!   `<WaterDir>/probe.node`.
//!
//! ## Limits
//!
//! - Trims the given path and the environment value; it does not check that the
//!   given addon exists.

/// Resolves the addon path from the argument, the environment or `WaterDir`.
pub(super) fn Fn(
	WaterDir:&std::path::Path,

	Given:&str,
) -> Result<String, String> {

	let Given = Given.trim();

	if !Given.is_empty() {
		return Ok(Given.to_string());
	}

	if let Ok(Env) = std::env::var("WATER_PROBE_PATH") {
		let Env = Env.trim();

		if !Env.is_empty() {
			return Ok(Env.to_string());
		}
	}

	let Candidate = WaterDir.join("probe.node");

	if Candidate.exists() {
		return Ok(Candidate.to_string_lossy().to_string());
	}

	Err("No_Probe_Path".into())
}
