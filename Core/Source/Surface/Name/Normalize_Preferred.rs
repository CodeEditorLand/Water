//! # Core::Surface::Name::Normalize_Preferred: schema-first normalization
//!
//! ## Contract
//!
//! - `Fn(Name, Schema, Dictionary) -> Option<Surface::Type>`: normalizes one
//!   observed `Port` preferring schema-declared symbols over dictionary-only
//!   surfaces: an exact schema symbol or final `/` segment equal to a schema
//!   symbol wins, then the same match against dictionary surfaces. Returns
//!   `None` otherwise (unmatched).
//!
//! ## Limits
//!
//! - Delegates matching to `Normalize::Fn`.

/// Normalizes one observed `Port` preferring schema-declared symbols over
/// dictionary-only surfaces: an exact schema symbol or final `/` segment equal
/// to a schema symbol wins, then the same match against dictionary surfaces.
/// Returns `None` otherwise (unmatched).
pub fn Fn(
	Name:&str,

	Schema:&BBTreeSet<Surface::Type>,

	Dictionary:&BBTreeSet<Surface::Type>,
) -> Option<Surface::Type> {

	if let Some(Surface) = super::Normalize::Fn(Name, Schema) {
		return Some(Surface);
	}

	super::Normalize::Fn(Name, Dictionary)
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::Identity::Surface;
