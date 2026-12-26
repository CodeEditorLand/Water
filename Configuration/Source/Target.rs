//! # LibraryWater::Target: split a comma-separated target list
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Vec<String>`: splits `Text` on every `,` into owned
//!   strings, preserving empty segments and surrounding whitespace.
//! - Refuses nothing: total (mechanism: `str::split`).
//!
//! ## Limits
//!
//! - Does not trim, validate, or deduplicate entries; `""` yields one empty
//!   string and `"a,,b"` yields three entries.

/// Splits `Text` on commas into owned target strings.
pub fn Fn(Text:&str) -> Vec<String> {

	Text.split(',').map(|Item| Item.to_string()).collect()
}
