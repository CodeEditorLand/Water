//! # Policy::Key_Name: exact property key name
//!
//! ## What this is
//!
//! Reads an exact property key name from the AST: static identifier or static
//! string literal.
//!
//! ## What it refuses
//!
//! - Computed or non-static keys: `None`.

use oxc_ast::ast::PropertyKey;

pub fn Fn(Key:&PropertyKey<'_>) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(Ident) => Some(Ident.name.to_string()),

		PropertyKey::StaticStringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}
