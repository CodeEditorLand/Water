//! # Shock::Probe::Switch::Multi: switch every target concurrently
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Mode>) -> Result<Vec<(String, String)>, String>`: validates
//!   `<Mode>` through `ValidateMode::Fn`, trims and drops blank targets,
//!   switches every target concurrently through `Fn::Fn`, and returns `(target,
//!   outcome)` pairs in target order.
//! - `MUST` encode a per-target failure with `Failure::Text`
//!   (`Error:<message>`) and continue the batch.
//!
//! ## Limits
//!
//! - Always returns `Ok` after mode validation: per-target failures are
//!   returned in the pairs.
//! - Blank target entries are filtered out, so output can be shorter than the
//!   input slice.

/// Switches the probe in every target concurrently, preserving target order.
///
/// # Errors
///
/// Returns `Bad_Mode` when `<Mode>` is neither `"on"` nor `"off"`; per-target
/// connect or call failures are returned in the pairs instead.
pub async fn Fn(
	Target:&[String],

	Mode:&str,
) -> Result<Vec<(String, String)>, String> {

	ValidateMode::Fn(Mode)?;

	let Trimmed:Vec<&str> = Target
		.iter()
		.map(|Target| Target.trim())
		.filter(|Target| !Target.is_empty())
		.collect();

	Ok(futures_util::future::join_all(Trimmed.iter().map(|Target| {
		let Target = *Target;

		async move {
			let Outcome = match super::Fn::Fn(Target, Mode).await {
				Ok(Value) => Value,

				Err(Error) => crate::Shock::Failure::Text(&Error),
			};

			(Target.to_string(), Outcome)
		}
	}))
	.await)
}

use super::ValidateMode;
