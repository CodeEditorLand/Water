//! # Core::Surface::Insert: exact non-empty name insertion
//!
//! ## Contract
//!
//! - `Fn(Set, Name)`: inserts a non-empty exact name verbatim into `Set`.
//!
//! ## Limits
//!
//! - Empty names are skipped; the name is not normalized.

/// Inserts a non-empty exact name verbatim.
pub(super) fn Fn(Set:&mut BBTreeSet<Surface::Type>, Name:&str) {

	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::Identity::Surface;
