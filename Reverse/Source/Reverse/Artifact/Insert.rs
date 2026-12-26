//! # Reverse::Reverse::Artifact::Insert: Insert
//!
//! ## Contract
//!
//! - Leaf `Insert` of `Reverse::Reverse::Artifact`; the parent router contract
//!   applies.

/// Inserts a non-empty exact name verbatim.
fn Fn(Set:&mut BBTreeSet<String>, Name:&str) {

	if !Name.is_empty() {
		Set.insert(Name.to_string());
	}
}

use bbtree::unsync::BBTreeSet;
