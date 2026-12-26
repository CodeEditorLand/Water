//! # Harness::Harness::Process::Supervisor::Drain::Check_Outcomes: Check Outcomes
//!
//! ## Contract
//!
//! - Leaf `Check_Outcomes` of `Harness::Harness::Process::Supervisor::Drain`;
//!   the parent router contract applies.

/// Refuses a batch where any target reported `Error:<message>`.
pub(in crate::Harness::Process::Supervisor) fn Fn(
	Label:&str,

	Pairs:&[(String, String)],
) -> Result<(), String> {

	for (Target, Outcome) in Pairs {
		if Outcome.starts_with("Error:") {
			return Err(format!("{}: {}: {}", Label, Target, Outcome));
		}
	}

	Ok(())
}
