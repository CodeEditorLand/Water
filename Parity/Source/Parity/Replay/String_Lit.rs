//! # Parity::Parity::Replay::String_Lit: String Lit
//!
//! ## Contract
//!
//! - Leaf `String_Lit` of `Parity::Parity::Replay`; the parent router contract
//!   applies.

/// Extracts a string literal from an expression.
pub(super) fn Fn(Expr:&syn::Expr) -> Option<String> {

	match Expr {
		syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Value), .. }) => {
			Some(Value.value())
		},

		syn::Expr::Group(Group) => Fn(&Group.expr),

		_ => None,
	}
}
