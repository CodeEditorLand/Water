//! # Core::Surface::Union::Union: union of two surface sets
//!
//! ## Contract
//!
//! - `Fn(Left, Right) -> BBTreeSet<Surface::Type>`: union of two surface sets.
//!
//! ## Limits
//!
//! - Clones both inputs; no filtering or normalization.

/// Union of two surface sets.
pub fn Fn(
	Left:&BBTreeSet<Surface::Type>,

	Right:&BBTreeSet<Surface::Type>,
) -> BBTreeSet<Surface::Type> {

	let mut Out = Left.clone();

	Out.extend(Right.iter().cloned());

	Out
}

use bbtree::unsync::BBTreeSet;

use crate::Surface::Identity::Surface;
