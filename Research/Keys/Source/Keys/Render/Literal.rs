//! # ResearchKeys::Keys::Render::Literal: Literal
//!
//! ## Contract
//!
//! - Leaf `Literal` of `ResearchKeys::Keys::Render`; the parent router contract applies.

/// Renders one escaped Rust string literal.
pub(super) fn Fn(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}
