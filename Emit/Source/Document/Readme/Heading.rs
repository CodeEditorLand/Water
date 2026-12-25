//! # Emit::Readme::Heading: override README heading fragment
//!
//! ## Contract
//!
//! - `Const:&str`: heading prose fragment for the generated override README.
//!
//! ## Limits
//!
//! - Literal prose fragment; `Readme::Fn` composes it.

/// Heading prose fragment, kept in its own file.
pub(super) const Const:&str =
	include_str!("../../../Assets/Override/Heading.md");
