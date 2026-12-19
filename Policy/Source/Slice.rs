//! # Policy::Slice: source span text with collapsed whitespace
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Span>) -> String`: slices a source span and collapses runs of
//!   whitespace to single spaces.
//! - `MUST` clamp span offsets to the text length.
//!
//! ## Limits
//!
//! - Empty, reversed or non-UTF-8-boundary ranges return an empty string.

use oxc_span::Span;

/// Slices a span and collapses whitespace runs to single spaces.
pub fn Fn(Text:&str, Span:Span) -> String {
	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len());

	if Start >= End {
		return String::new();
	}

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
