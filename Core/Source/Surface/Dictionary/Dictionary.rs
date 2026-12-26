//! # Core::Surface::Dictionary::Dictionary: dictionary surfaces
//!
//! ## Contract
//!
//! - `Fn(Value) -> BBTreeSet<Surface::Type>`: dictionary surfaces from
//!   `Dictionary.json` JSON (`surfaces` array), deduplicated, sorted,
//!   non-empty.
//!
//! ## Limits
//!
//! - Validation errors are discarded and yield an empty set.

/// Dictionary surfaces from `Dictionary.json` JSON (`surfaces` array),
/// deduplicated, sorted, non-empty.
pub fn Fn(Value:&Value) -> BBTreeSet<Surface::Type> {

	super::Dictionary_Checked::Fn(Value).unwrap_or_default()
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Surface::Identity::Surface;
