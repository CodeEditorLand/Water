//! # Shock::Multi: attach to several targets
//!
//! ## What this is
//!
//! Comma-separated targets (`host:port,host:port`): `Attach` each in order,
//! returning `(target, outcome)` pairs.
//!
//! ## What it refuses
//!
//! - The first attach failure.

/// Attaches to every target.
pub fn Fn(
	Targets:&[String],
	WaterDir:&std::path::Path,
	ProbePath:&str,
) -> Result<Vec<(String, String)>, String> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for Target in Targets.iter() {
		let Trimmed = Target.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Outcome = crate::Shock::Attach::Fn(Trimmed, WaterDir, ProbePath)?;

		Out.push((Trimmed.to_string(), Outcome));
	}

	Ok(Out)
}
