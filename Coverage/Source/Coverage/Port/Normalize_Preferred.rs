//! # Coverage::Coverage::Port::Normalize_Preferred: schema-first normalization
//!
//! ## Contract
//!
//! - `Fn(Port, Schema, Dictionary) -> Option<String>`: normalizes one observed
//!   `Port` preferring schema-declared symbols over dictionary-only surfaces:
//!   an exact schema symbol or final `/` segment equal to a schema symbol wins,
//!   then the same match against dictionary surfaces. Returns `None` otherwise
//!   (unmatched).
//!
//! ## Limits
//!
//! - Delegates to `Core::Surface::Name::Normalize_Preferred::Fn`.

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (unmatched).
pub fn Fn(
	Port:&str,

	Schema:&BBTreeSet<String>,

	Dictionary:&BBTreeSet<String>,
) -> Option<String> {

	Core::Surface::Name::Normalize_Preferred::Fn(Port, Schema, Dictionary)
}

use bbtree::unsync::BBTreeSet;
