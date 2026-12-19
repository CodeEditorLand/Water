//! # Water::Token: tokenising and plural-tolerant token comparison
//!
//! ## Contract
//!
//! - Re-exports `Lexical::Token::{Key, Same, Tokens}`: PascalCase token
//!   splitting, plural-tolerant token equality (`lens` ~ `lenses`) and the
//!   whole-name key (`provide`/`prepare` stripped, lowercase alphanumerics).
//!
//! ## Limits
//!
//! - This module defines no logic of its own; the implementation lives once in
//!   the `Lexical` substrate crate.

pub use Lexical::Token::{Key, Same, Tokens};
