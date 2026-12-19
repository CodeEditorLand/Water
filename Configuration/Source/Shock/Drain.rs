//! # Shock::Drain: read the in-memory events of a target
//!
//! ## What this is
//!
//! Evaluates `globalThis.__WaterNative.drain()` in the target: the addon
//! returns its event store as a JSON array string.
//!
//! ## What it refuses
//!
//! - Connect or evaluation failures.

/// Drains the in-memory events from `Target`, returns JSON.
pub fn Fn(Target:&str) -> Result<String, String> {
	let mut Stream = crate::Shock::Connect::Fn(Target)?;
	let Expression = "(globalThis.__WaterNative && globalThis.__WaterNative.drain) ? globalThis.__WaterNative.drain() : '[]'";

	crate::Shock::Evaluate::Fn(&mut Stream, 1, Expression)
}
