//! # Core::Surface::Name::Normalize: exact declared-surface normalization
//!
//! ## Contract
//!
//! - `Fn(Name, Declared) -> Option<Surface::Type>`: normalizes one observed
//!   `Port` 1:1 to an exact declared surface: the whole port when it is
//!   declared, otherwise its final `/`-separated segment when that is declared.
//!   Returns `None` otherwise (unmatched).
//!
//! ## Limits
//!
//! - Exact names or final `/` segments only; no fuzzy or case-insensitive
//!   matching.

/// Normalizes one observed `Port` 1:1 to an exact declared surface: the whole
/// port when it is declared, otherwise its final `/`-separated segment when
/// that is declared. Returns `None` otherwise (unmatched).
pub fn Fn(
	Name:&str,

	Declared:&BBTreeSet<Surface::Type>,
) -> Option<Surface::Type> {

	if Declared.contains(Name) {
		return Some(Name.to_string());
	}

	let Last = Name.rsplit('/').next()?;

	if Last != Name && Declared.contains(Last) {
		return Some(Last.to_string());
	}

	None
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::Identity::Surface;
