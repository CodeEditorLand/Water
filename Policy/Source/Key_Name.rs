//! # Policy::Key_Name: exact property key name
//!
//! ## Contract
//!
//! - `Fn(<Key>) -> Option<String>`: reads an exact property key name from the
//!   AST as a static identifier or static string literal.
//! - Refuses computed and other non-static keys (mechanism: `Option`).
//!
//! ## Limits
//!
//! - String literals whose value is not a UTF-8 string return `None`.

use oxc_ast::ast::PropertyKey;

/// Reads an exact static property key name, or `None` when computed.
pub fn Fn(Key:&PropertyKey<'_>) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(Ident) => Some(Ident.name.to_string()),

		PropertyKey::StaticStringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}
