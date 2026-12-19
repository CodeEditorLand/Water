//! # Policy::Slice: source span text with collapsed whitespace
//!
//! ## What this is
//!
//! Slices a source span and collapses runs of whitespace to single spaces.
//!
//! ## What it refuses
//!
//! - Empty or out-of-range spans: empty string.

use oxc_span::Span;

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
