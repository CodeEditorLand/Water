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
pub fn Fn(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len());

	for Each in Text.chars() {
		match Each {
			'"' => Out.push_str("\\\""),

			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each if (Each as u32) < 0x20 => {
				Out.push_str(&format!("\\u{:04x}", Each as u32));
			},

			Each => Out.push(Each),
		}
	}

	Out
}
