//! # Shock::Probe::Switch::ValidateMode: shared mode check
//!
//! ## Contract
//!
//! - `Fn(<Mode>) -> Result<(), String>`: accepts only `"on"` or `"off"`;
//!   otherwise returns `Bad_Mode`.
//!
//! ## Limits
//!
//! - Case-sensitive exact match; no trimming.

/// Accepts only `"on"` or `"off"`.
pub(super) fn Fn(Mode:&str) -> Result<(), String> {

	if Mode != "on" && Mode != "off" {
		return Err("Bad_Mode".into());
	}

	Ok(())
}
