//! # Policy::Evidence::Test_Source::Collapsed: collapsed span text
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Start>, <End>) -> String`: span text with whitespace
//!   collapsed to single spaces.
//!
//! ## Limits
//!
//! - Out-of-range spans are clamped to the text length.

/// Collapses whitespace in a byte span of `Text`.
pub fn Fn(Text:&str, Start:usize, End:usize) -> String {

	let Start = Start.min(Text.len());

	let End = End.min(Text.len());

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
