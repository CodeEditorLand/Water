//! # Shock::Probe::Switch::Fn: switch the probe in one target
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Mode>) -> Result<String, String>`: validates `<Mode>`
//!   through `ValidateMode::Fn`, connects to `<Target>` and calls
//!   `Script::Switch::Text` with `<Mode>` through `Call::Fn`. When `<Mode>` is
//!   `"on"` the compiled script also records one `CDP/switch` row carrying the
//!   target `Flow`/`PID` so CDP-driven activation is evidenced in the drained
//!   events; a record failure surfaces as a call failure instead of being
//!   swallowed.
//!
//! ## Limits
//!
//! - The script call is not awaited for a promise result.

/// Switches the probe in `Target` on or off.
///
/// # Errors
///
/// Returns `Bad_Mode` when `<Mode>` is neither `"on"` nor `"off"`, or a
/// connect or call failure.
pub async fn Fn(Target:&str, Mode:&str) -> Result<String, String> {

	ValidateMode::Fn(Mode)?;

	let mut Stream = crate::Shock::Connect::Fn(Target).await?;

	crate::Shock::Call::Fn(&mut Stream, Script::Switch::Text, Mode).await
}

use super::ValidateMode;
