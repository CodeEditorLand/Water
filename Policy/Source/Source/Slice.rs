//! # Policy::Source::Slice: source span text with collapsed whitespace
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Span>) -> String`: slices a source span and collapses runs of
//!   whitespace to single spaces, delegating to
//!   `Schema::Schema::Collect::Slice::Fn`.
//! - `MUST` clamp span offsets to the text length.
//!
//! ## Limits
//!
//! - Empty, reversed or non-UTF-8-boundary ranges return an empty string.

/// Slices a span and collapses whitespace runs to single spaces.
pub fn Fn(Text:&str, Span:Span) -> String {

	Schema::Schema::Collect::Slice::Fn(Text, Span)
}

use Syntactic::TypeScript::Oxc::Span;
