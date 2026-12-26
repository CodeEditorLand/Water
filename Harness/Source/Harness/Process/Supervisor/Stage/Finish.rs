//! # Harness::Harness::Process::Supervisor::Stage::Finish: Finish
//!
//! ## Contract
//!
//! - Leaf `Finish` of `Harness::Harness::Process::Supervisor::Stage`; the
//!   parent router contract applies.

/// Combines the post-launch outcome, child stop and log capture results.
pub(in crate::Harness::Process::Supervisor) fn Fn(
	Outcome:Result<Value, String>,

	Stopped:Result<(), String>,

	Captured:Result<(), String>,
) -> Result<Value, String> {

	match (Outcome, Stopped, Captured) {
		(Err(Error), ..) => Err(Error),

		(Ok(_), Err(Error), _) => Err(Error),

		(Ok(_), Ok(()), Err(Error)) => Err(Error),

		(Ok(Value), Ok(()), Ok(())) => Ok(Value),
	}
}

use serde_json::Value;
