//! # Water::Token: tokenising and plural-tolerant token comparison
//!
//! ## What this is
//!
//! Water's names for the shared `Lexical::Token` helpers: PascalCase token
//! splitting, plural-tolerant token equality (`lens` ~ `lenses`), and the
//! whole-name key (`provide`/`prepare` stripped, lowercase alphanumerics).
//! `Map`, `Surface` and callers import this module; the logic lives once in
//! the `Lexical` substrate crate.
//!
//! ## What it refuses
//!
//! - Nothing: pure string helpers.

pub use Lexical::Token::{Key, Same, Tokens};
