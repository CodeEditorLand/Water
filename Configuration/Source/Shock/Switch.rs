//! # Shock::Switch: toggle the probe switch in a target
//!
//! ## What this is
//!
//! Evaluates `Script::Switch::Text` and calls it with `"on"` or `"off"` via
//! `Runtime.callFunctionOn` (no JavaScript built in Rust).
//!
//! ## What it refuses
//!
//! - Connect or evaluation failures.

/// Switches the probe in `Target` on or off.
pub fn Fn(Target:&str, Mode:&str) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target)?;

	crate::Shock::Call::Fn(&mut Stream, ::Script::Switch::Text, Mode)
}

/// Switches the probe in every target on or off.
pub fn Multi(Targets:&[String], Mode:&str) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Outcome = Fn(Trimmed, Mode)?;

		Out.push((Trimmed.to_string(), Outcome));
	}

	Ok(Out)
}
