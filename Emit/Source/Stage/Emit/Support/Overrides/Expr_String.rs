//! # Emit::Emit::Support::Overrides::Expr_String: string literal from an override field
//!
//! ## Contract
//!
//! - `Fn(Expr:&syn::Expr) -> Option<String>`: extracts a string literal from an
//!   override row field expression, unwrapping groups.
//!
//! ## Limits
//!
//! - Returns `None` for any non-string expression.

/// Extracts a string literal from an override row field expression.
pub(in super::super::super) fn Fn(Expr:&syn::Expr) -> Option<String> {

	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => Fn(&Group.expr),

		_ => None,
	}
}
