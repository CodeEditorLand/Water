//! # Emit::Readme::Intro: override README introduction fragment
//!
//! ## Contract
//!
//! - `Const:&str`: introduction paragraph fragment for the generated override
//!   README.
//!
//! ## Limits
//!
//! - Literal prose fragment; `Readme::Fn` composes it.

/// Introduction paragraph fragment.
pub(super) const Const:&str = include_str!("../../../Assets/Override/Intro.md");
