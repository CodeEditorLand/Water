//! # Policy::Contract::Key_Name: exact property key name
//!
//! ## Contract
//!
//! - `Fn(<Key>) -> Option<String>`: reads an exact property key name from the
//!   AST as a static identifier or static string literal, delegating to
//!   `Schema::Schema::Collect::Key_Name::Fn`.
//! - Refuses computed and other non-static keys (mechanism: `Option`).
//!
//! ## Limits
//!
//! - String literals whose value is not a UTF-8 string return `None`.

/// Reads an exact static property key name, or `None` when computed.
pub fn Fn(Key:&PropertyKey<'_>) -> Option<String> {

	Schema::Schema::Collect::Key_Name::Fn(Key)
}

use Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey;
