//! # LibraryExtension::Build::Policy::Entry: Entry
//!
//! ## Contract
//!
//! - Leaf `Entry` of `LibraryExtension::Build::Policy`; the parent router
//!   contract applies.

/// One strategy map entry: exact surface plus its policy classifications.
pub(super) fn Fn(Surface:&Policy_Surface) -> serde_json::Value {

	serde_json::json!({
		"Channel": Surface.Channel,
		"Effect": Surface.Effect,
		"Reason": Surface.Reason,
		"Strategy": Surface.Strategy,
		"Surface": Surface.Surface,
	})
}

use super::Policy_Surface::Struct as Policy_Surface;
