//! # Policy::Source::Digest::Text: lowercase hex sha256 over text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: lowercase hex sha256 over UTF-8 text.
//! - `MUST` emit lowercase hex only.
//!
//! ## Limits
//!
//! - Delegates to `Digest::Hex`; no normalization of the text.

/// Lowercase hex sha256 over text.
pub fn Fn(Text:&str) -> String { super::Hex(Text.as_bytes()) }
