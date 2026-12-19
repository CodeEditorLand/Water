//! # Reverse::Identity::Preferred: schema-first normalization
//!
//! ## What this is
//!
//! Delegates to `Core::Surface::Normalize_Preferred`: schema symbols win
//! over dictionary-only surfaces.
//!
//! ## What it refuses
//!
//! - Nothing: returns `None` for a gap row.

use std::collections::BTreeSet;

pub fn Fn(
	Port:&str,

	Schema:&BTreeSet<String>,

	Dictionary:&BTreeSet<String>,
) -> Option<String> {
	Core::Surface::Normalize_Preferred(Port, Schema, Dictionary)
}
