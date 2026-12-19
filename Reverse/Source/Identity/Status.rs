//! # Reverse::Identity::Status: per-surface status
//!
//! ## What this is
//!
//! Observed wins over emitted; a declared surface in neither set is
//! `declared_only`.
//!
//! ## What it refuses
//!
//! - Nothing: pure predicate.

use std::collections::BTreeSet;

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
