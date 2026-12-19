//! # Shock::MultiDrain: drain several targets
//!
//! ## What this is
//!
//! `Drain` each target in order, returning `(target, json)` pairs.
//!
//! ## What it refuses
//!
//! - The first drain failure.

/// Drains every target.
pub fn Fn(Targets:&[String]) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Text = crate::Shock::Drain::Fn(Trimmed)?;

		Out.push((Trimmed.to_string(), Text));
	}

	Ok(Out)
}
