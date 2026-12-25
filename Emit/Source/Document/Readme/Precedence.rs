//! # Emit::Readme::Precedence: override README precedence fragment
//!
//! ## Contract
//!
//! - `Const:&str`: precedence paragraph fragment for the generated override
//!   README.
//!
//! ## Limits
//!
//! - Literal prose fragment; `Readme::Fn` composes it.

/// Precedence paragraph fragment.
pub(super) const Const:&str =
	include_str!("../../../Assets/Override/Precedence.md");
