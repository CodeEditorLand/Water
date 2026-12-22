//! # Emit::Escape: escape a string for a Rust string literal
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> String`: escapes `"`, `\`, newline, carriage return, tab
//!   and control characters below `0x20` as `\uXXXX`; other characters pass
//!   through unchanged.
//!
//! ## Limits
//!
//! - Pure transform; it does not add the surrounding quotes or escape non-ASCII
//!   line separators.

/// Escapes `Text` into the body of a Rust string literal.
pub fn Fn(Text:&str) -> String { Hosted::Escape::Rust::Fn(Text) }
