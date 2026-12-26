//! # Reverse::Identity::Preferred: schema-first normalization
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Schema>, <Dictionary>) -> Option<String>`: delegates to
//!   `Core::Surface::Name::Normalize_Preferred::Fn`, where schema symbols win
//!   over dictionary-only surfaces.
//! - Refuses a gap row with `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Pure delegate: preference rules are defined by
//!   `Core::Surface::Name::Normalize_Preferred::Fn`.

/// Normalizes a port preferring schema symbols over dictionary surfaces.
pub fn Fn(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Option<String> {

	Core::Surface::Name::Normalize_Preferred::Fn(Port, Schema, Dictionary)
}

use bbtree::unsync::BBTreeSet;
