//! # Emit::Readme::Defaults: override README defaults fragment
//!
//! ## Contract
//!
//! - `Const:&str`: generated-defaults paragraph fragment for the generated
//!   override README.
//!
//! ## Limits
//!
//! - Literal prose fragment; `Readme::Fn` composes it.

/// Generated-defaults paragraph fragment.
pub(super) const Const:&str =
	include_str!("../../../Assets/Override/Defaults.md");
