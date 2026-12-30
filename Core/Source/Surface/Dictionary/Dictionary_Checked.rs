//! # Core::Surface::Dictionary::Dictionary_Checked: validated dictionary surfaces
//!
//! ## Contract
//!
//! - `Fn(Value) -> Result<BBTreeSet<Surface::Type>, String>`: validated
//!   dictionary surfaces with canonical error text: a missing `surfaces` array
//!   or a non-string entry refuses.
//!
//! ## Limits
//!
//! - Delegates to `Hosted::Dictionary::Checked::Fn`.

/// Validated dictionary surfaces with canonical error text: a missing
/// `surfaces` array or a non-string entry refuses.
pub fn Fn(Value:&Value) -> Result<BBTreeSet<Surface::Type>, String> {

	Hosted::Dictionary::Checked::Fn(Value)
}

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

use crate::Surface::Identity::Surface;
