//! # Policy::Evidence::Test_Source::Position: 1-based line and column
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Offset>) -> (usize, usize)`: 1-based line and column for a
//!   byte offset.
//!
//! ## Limits
//!
//! - An offset past the text end is clamped to the whole text.

/// Computes 1-based line and column for a byte offset.
pub fn Fn(Text:&str, Offset:usize) -> (usize, usize) {

	let Prefix = Text.get(..Offset).unwrap_or("");

	(
		Prefix.matches('\n').count() + 1,

		Prefix
			.rsplit('\n')
			.next()
			.map(|Each| Each.chars().count() + 1)
			.unwrap_or(1),
	)
}
