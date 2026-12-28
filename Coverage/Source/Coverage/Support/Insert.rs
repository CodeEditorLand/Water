//! # Coverage::Coverage::Support::Insert: exact non-empty name insertion
//!
//! ## Contract
//!
//! - `Fn(Set, Name)`: inserts a non-empty exact name verbatim into `Set`.
//!
//! ## Limits
//!
//! - Empty names are skipped; the name is not normalized.

/// Inserts a non-empty exact name verbatim.
pub(crate) fn Fn(Set:&mut BBTreeSet<String>, Name:&str) {

	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}

use bbtree::unsync::BBTreeSet;
