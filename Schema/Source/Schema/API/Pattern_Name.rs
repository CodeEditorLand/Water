//! # Schema::Schema::API::Pattern_Name: binding pattern name
//!
//! ## What this is
//!
//! Reads an exact binding name, or the pattern text for a destructured
//! parameter.
//!
//! ## What it refuses
//!
//! - Nothing: falls back to the exact source slice.

use oxc_ast::ast::BindingPattern;
use oxc_span::GetSpan;

pub fn Fn(Pattern:&BindingPattern<'_>, Text:&str) -> String {
	match Pattern {
		BindingPattern::BindingIdentifier(Identifier) => {
			Identifier.name.to_string()
		},

		_ => super::super::Slice(Text, Pattern.span()),
	}
}
