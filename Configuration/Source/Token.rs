//! # LibraryWater::Token: tokenising and plural-tolerant token comparison
//!
//! ## Contract
//!
//! - Tokenising and plural-tolerant token comparison are owned by
//!   `Lexical::Lexeme::Token::{Key, Same, Tokens}::Fn`: PascalCase token
//!   splitting, plural-tolerant token equality (`lens` ~ `lenses`) and the
//!   whole-name key (`provide`/`prepare` stripped, lowercase alphanumerics).
//!
//! ## Limits
//!
//! - This module defines no logic of its own; the implementation lives once in
//!   the `Lexical` substrate crate.
