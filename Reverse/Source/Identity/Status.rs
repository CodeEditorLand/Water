//! # Reverse::Identity::Status: per-surface status
//!
//! ## Contract
//!
//! - `Fn(<Surface>, <Observed>, <Emitted>) -> &'static str`: returns `observed`
//!   when the surface is observed, else `emitted` when emitted, else
//!   `declared_only`.
//! - `MUST` prefer observed over emitted when both contain the surface.
//!
//! ## Limits
//!
//! - Only the three status strings are produced; declared membership is assumed
//!   by the caller.

use std::collections::BTreeSet;

/// Returns `observed`, `emitted` or `declared_only` for one surface.
pub fn Fn(
	Surface:&str,

	Observed:&BTreeSet<String>,

	Emitted:&BTreeSet<String>,
) -> &'static str {
	if Observed.contains(Surface) {
		"observed"
	} else if Emitted.contains(Surface) {
		"emitted"
	} else {
		"declared_only"
	}
}
