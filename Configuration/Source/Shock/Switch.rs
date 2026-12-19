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
pub async fn Fn(Target:&str, Mode:&str) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Call::Fn(&mut Stream, Script::Switch::Text, Mode).await
}

/// Switches the probe in every target on or off.
pub async fn Multi(
	Targets:&[String],

	Mode:&str,
) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		Out.push((Trimmed.to_string(), Fn(Trimmed, Mode).await?));
	}

	Ok(Out)
}
